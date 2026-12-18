use crate::bulk_crud_repository::BulkCRUDRepository;
use crate::create_enrichment_strategy::{dict_key, missing};
use crate::datasource_error::DatasourceError;
use crate::delete_enrichment_strategy::{link_where, predicate};
use crate::enrichment::Enrichment;
use crate::enrichment_property_type::EnrichmentPropertyType;
use crate::entity::Entity;
use crate::readonly_enrichment_strategy::where_equals;
use crate::result::Result;
use crate::row::Row;
use crate::row_source::{RowLookup, RowWriter, ViaRows, ViaWrite};
use crate::schema::Schema;
use crate::tree_create_enrichment_strategy::node_key;
use crate::value::Value;
use crate::write_mode::WriteMode;
use crate::{Operator, Where};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CreateKind {
    Default,
    Tree,
    Graph,
}

pub(crate) enum PersistKind {
    Children,
    Linked,
}

pub(crate) struct PersistSpec {
    pub enrichment: Enrichment,
    pub lookup: Arc<dyn RowLookup>,
    pub writer: Option<Arc<dyn RowWriter>>,
    pub bulk: Option<Arc<BulkCRUDRepository>>,
    pub kind: PersistKind,
}

impl Clone for PersistSpec {
    fn clone(&self) -> Self {
        Self {
            enrichment: self.enrichment.clone(),
            lookup: Arc::clone(&self.lookup),
            writer: self.writer.clone(),
            bulk: self.bulk.clone(),
            kind: match self.kind {
                PersistKind::Children => PersistKind::Children,
                PersistKind::Linked => PersistKind::Linked,
            },
        }
    }
}

impl PersistSpec {
    pub(crate) fn children<R: crate::entity::Entity>(
        enrichment: Enrichment,
        via: Arc<dyn crate::repository::IReadonlyRepository<R>>,
        persist: Option<Arc<dyn crate::repository::ICRUDRepository<R>>>,
        bulk: Option<Arc<BulkCRUDRepository>>,
    ) -> Self {
        Self {
            lookup: Arc::new(ViaRows { via }),
            writer: persist.map(|via| Arc::new(ViaWrite { via }) as Arc<dyn RowWriter>),
            bulk,
            enrichment,
            kind: PersistKind::Children,
        }
    }

    pub(crate) fn linked<R: crate::entity::Entity, L: crate::entity::Entity>(
        enrichment: Enrichment,
        via: Arc<dyn crate::repository::IReadonlyRepository<R>>,
        link: Arc<dyn crate::repository::ICRUDRepository<L>>,
    ) -> Self {
        Self {
            lookup: Arc::new(ViaRows { via }),
            writer: Some(Arc::new(ViaWrite { via: link })),
            bulk: None,
            enrichment,
            kind: PersistKind::Linked,
        }
    }

    pub(crate) fn destination(&self, name: &str) -> bool {
        self.enrichment.destination_property == name
    }
}

pub(crate) fn persist_names(specs: &[PersistSpec]) -> Vec<String> {
    specs
        .iter()
        .map(|spec| spec.enrichment.destination_property.clone())
        .collect()
}

pub(crate) fn mapped_sources(specs: &[PersistSpec], column: impl Fn(&str) -> String) -> Vec<(String, String)> {
    specs
        .iter()
        .filter(|spec| {
            spec.enrichment.r#type == EnrichmentPropertyType::Object && spec.enrichment.association.is_none()
        })
        .map(|spec| {
            let source = spec.enrichment.source_property.clone();
            let mapped = column(&source);
            (source, mapped)
        })
        .collect()
}

pub(crate) fn sources(specs: &[PersistSpec], column: impl Fn(&str) -> String) -> HashSet<String> {
    mapped_sources(specs, column)
        .into_iter()
        .flat_map(|(source, mapped)| [source, mapped])
        .collect()
}

pub(crate) fn destinations(specs: &[PersistSpec], name: &str) -> bool {
    specs.iter().any(|spec| spec.destination(name))
}

#[inline(never)]
pub(crate) async fn persist_rows(
    specs: &[PersistSpec],
    parents: &mut [Row],
    mode: WriteMode,
    create_kind: CreateKind,
    skip_unloaded: bool,
    graph_link: Option<&dyn RowWriter>,
) -> Result<()> {
    for spec in specs {
        persist_spec(spec, parents, mode, create_kind, skip_unloaded, graph_link).await?;
    }
    Ok(())
}

async fn persist_spec(
    spec: &PersistSpec,
    parents: &mut [Row],
    mode: WriteMode,
    create_kind: CreateKind,
    skip_unloaded: bool,
    graph_link: Option<&dyn RowWriter>,
) -> Result<()> {
    let enrichment = &spec.enrichment;
    if matches!(enrichment.r#type, EnrichmentPropertyType::Custom) {
        return Err(DatasourceError::message(format!(
            "Unsupported enrichment type \"{:?}\"",
            enrichment.r#type
        )));
    }
    if matches!(spec.kind, PersistKind::Linked)
        || (enrichment.association.is_some() && !matches!(create_kind, CreateKind::Graph))
    {
        let writer = spec.writer.as_ref().ok_or_else(|| {
            DatasourceError::message(format!(
                "Deep write requires a CRUD repository for \"{}\"",
                enrichment.destination_property
            ))
        })?;
        return persist_linked(spec, writer.as_ref(), parents, mode, skip_unloaded).await;
    }
    if enrichment.r#type == EnrichmentPropertyType::List && enrichment.related_property.is_some() {
        return Ok(());
    }
    if enrichment.r#type != EnrichmentPropertyType::List && enrichment.r#type != EnrichmentPropertyType::Dictionary {
        return Ok(());
    }
    let writer = spec.writer.as_ref().ok_or_else(|| {
        DatasourceError::message(format!(
            "Deep write requires a CRUD repository for \"{}\"",
            enrichment.destination_property
        ))
    })?;
    persist_children(spec, writer.as_ref(), parents, mode, create_kind, skip_unloaded, graph_link).await
}

async fn persist_linked(
    spec: &PersistSpec,
    writer: &dyn RowWriter,
    parents: &mut [Row],
    mode: WriteMode,
    skip_unloaded: bool,
) -> Result<()> {
    let enrichment = &spec.enrichment;
    for parent in parents.iter_mut() {
        if skip(parent, &enrichment.destination_property, mode, skip_unloaded) {
            continue;
        }
        match mode {
            WriteMode::Create => create_links(writer, enrichment, parent).await?,
            WriteMode::Update => update_linked(writer, enrichment, parent).await?,
            WriteMode::Delete => delete_linked(writer, enrichment, parent).await?,
        }
    }
    Ok(())
}

async fn persist_children(
    spec: &PersistSpec,
    writer: &dyn RowWriter,
    parents: &mut [Row],
    mode: WriteMode,
    create_kind: CreateKind,
    skip_unloaded: bool,
    graph_link: Option<&dyn RowWriter>,
) -> Result<()> {
    let enrichment = &spec.enrichment;
    if mode == WriteMode::Create {
        if let Some(bulk) = &spec.bulk {
            return create_bulk(bulk, enrichment, parents, skip_unloaded).await;
        }
    }
    for parent in parents.iter_mut() {
        if skip(parent, &enrichment.destination_property, mode, skip_unloaded) {
            continue;
        }
        match (mode, create_kind) {
            (WriteMode::Create, CreateKind::Tree) => tree_create(writer, enrichment, parent).await?,
            (WriteMode::Create, CreateKind::Graph) => {
                let link = graph_link.unwrap_or(writer);
                graph_create(writer, link, enrichment, parent).await?;
            }
            (WriteMode::Create, _) => create_children(writer, enrichment, parent).await?,
            (WriteMode::Update, _) => update_children(writer, enrichment, parent).await?,
            (WriteMode::Delete, _) => delete_children(writer, enrichment, parent).await?,
        }
    }
    Ok(())
}

async fn create_bulk(
    bulk: &BulkCRUDRepository,
    enrichment: &Enrichment,
    parents: &mut [Row],
    skip_unloaded: bool,
) -> Result<()> {
    let mut children = Vec::new();
    let mut chunks = Vec::new();
    for parent in parents.iter() {
        if skip(parent, &enrichment.destination_property, WriteMode::Create, skip_unloaded) {
            chunks.push(None);
            continue;
        }
        let rows = collect_children(parent, enrichment, &bulk.schema().clone())?;
        chunks.push(Some(rows.len()));
        children.extend(rows);
    }
    if children.is_empty() {
        return Ok(());
    }
    children = bulk.create_bulk(&mut children).await?;
    let mut at = 0;
    for (parent, chunk) in parents.iter_mut().zip(chunks) {
        let Some(count) = chunk else { continue };
        parent.set_payload(&enrichment.destination_property, children[at..at + count].to_vec())?;
        at += count;
    }
    Ok(())
}

fn skip(parent: &Row, into: &str, mode: WriteMode, skip_unloaded: bool) -> bool {
    skip_unloaded && mode != WriteMode::Delete && !parent.has(into)
}

fn children_rows(enrichment: &Enrichment, parent: &Row, schema: &Schema) -> Result<Vec<Row>> {
    if enrichment.r#type == EnrichmentPropertyType::Dictionary {
        dictionary_rows(enrichment, parent, schema)
    } else {
        Ok(parent.payload(&enrichment.destination_property))
    }
}

fn dictionary_rows(enrichment: &Enrichment, parent: &Row, schema: &Schema) -> Result<Vec<Row>> {
    let key_name = enrichment.map_key()?;
    parent
        .payload(&enrichment.destination_property)
        .into_iter()
        .map(|row| {
            let mut child = Row::new();
            let key = row
                .get(key_name)
                .cloned()
                .or_else(|| row.get("key").cloned())
                .unwrap_or(Value::Null);
            child.insert(key_name.to_string(), key);
            if let Some(select) = enrichment.related_property.as_deref() {
                child.insert(select.to_string(), row.get(select).cloned().unwrap_or(Value::Null));
            } else {
                for name in enrichment.value_columns(schema)? {
                    if let Some(cell) = row.get(&name).cloned() {
                        child.insert(name, cell);
                    }
                }
            }
            Ok(child)
        })
        .collect()
}

fn collect_children(parent: &Row, enrichment: &Enrichment, schema: &Schema) -> Result<Vec<Row>> {
    let mut related = children_rows(enrichment, parent, schema)?;
    if related.is_empty() {
        return Ok(related);
    }
    let mut error = None;
    enrichment.each_pair(|source_name, related_key| {
        if error.is_some() {
            return;
        }
        match required(parent, source_name, &enrichment.destination_property) {
            Ok(key) => {
                for row in &mut related {
                    row.set(related_key, key.clone());
                }
            }
            Err(err) => error = Some(err),
        }
    });
    if let Some(err) = error {
        return Err(err);
    }
    Ok(related)
}

fn required(parent: &Row, name: &str, into: &str) -> Result<Value> {
    parent
        .cell(name)
        .filter(|value| !missing(value))
        .ok_or_else(|| DatasourceError::message(format!("{into} requires \"{name}\"")))
}

pub(crate) fn related_ids(parent: &Row, enrichment: &Enrichment) -> Result<Vec<Value>> {
    let mut ids = Vec::new();
    let mut seen = HashSet::new();
    for related in parent.payload(&enrichment.destination_property) {
        let id = related.get(&enrichment.related_key).cloned().ok_or_else(|| {
            DatasourceError::message(format!(
                "{} requires \"{}\"",
                enrichment.destination_property, enrichment.related_key
            ))
        })?;
        if missing(&id) {
            return Err(DatasourceError::message(format!(
                "{} requires \"{}\"",
                enrichment.destination_property, enrichment.related_key
            )));
        }
        if seen.insert(id.wire_text()) {
            ids.push(id);
        }
    }
    Ok(ids)
}

async fn create_children(writer: &dyn RowWriter, enrichment: &Enrichment, parent: &mut Row) -> Result<()> {
    let mut related = children_rows(enrichment, parent, &writer.schema())?;
    if enrichment.r#type == EnrichmentPropertyType::Dictionary {
        let key_name = enrichment.map_key()?;
        related.sort_by(|left, right| dict_key(left, key_name).cmp(&dict_key(right, key_name)));
    }
    if related.is_empty() {
        return Ok(());
    }
    for (source_name, related_key) in enrichment.pairs() {
        let key = required(parent, &source_name, &enrichment.destination_property)?;
        for child in &mut related {
            child.insert(related_key.clone(), key.clone());
        }
    }
    for child in related {
        writer.create_row(child).await?;
    }
    Ok(())
}

async fn create_links(writer: &dyn RowWriter, enrichment: &Enrichment, parent: &Row) -> Result<()> {
    let association = enrichment
        .association
        .as_ref()
        .ok_or_else(|| DatasourceError::message("Missing association"))?;
    let parent_key = required(parent, &enrichment.source_property, &enrichment.destination_property)?;
    for id in related_ids(parent, enrichment)? {
        let mut row = Row::new();
        row.insert(association.parent.clone(), parent_key.clone());
        row.insert(association.related.clone(), id);
        writer.create_row(row).await?;
    }
    Ok(())
}

pub(crate) async fn tree_create(writer: &dyn RowWriter, enrichment: &Enrichment, parent: &mut Row) -> Result<()> {
    let mut inserted = HashMap::new();
    tree_create_inner(writer, enrichment, parent, &mut inserted).await
}

fn tree_create_inner<'a>(
    writer: &'a dyn RowWriter,
    enrichment: &'a Enrichment,
    parent: &'a mut Row,
    inserted: &'a mut HashMap<String, Value>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send + 'a>> {
    Box::pin(async move {
        let parent_id = required(parent, &enrichment.source_property, &enrichment.destination_property)?;
        inserted.insert(node_key(parent)?, parent_id);
        let related = children_rows(enrichment, parent, &writer.schema())?;
        for mut child in related {
            for (source, related_key) in enrichment.pairs() {
                let key = required(parent, &source, &enrichment.destination_property)?;
                child.insert(related_key, key);
            }
            let key = node_key(&child)?;
            if inserted.contains_key(&key) {
                return Err(DatasourceError::message(format!("Tree create cycle at \"{key}\"")));
            }
            let mut created = writer.create_row(child).await?;
            let related_id = required(&created, &enrichment.source_property, &enrichment.destination_property)?;
            inserted.insert(key, related_id);
            tree_create_inner(writer, enrichment, &mut created, inserted).await?;
        }
        Ok(())
    })
}

pub(crate) async fn graph_create(
    nodes: &dyn RowWriter,
    link: &dyn RowWriter,
    enrichment: &Enrichment,
    parent: &mut Row,
) -> Result<()> {
    let mut inserted = HashMap::new();
    graph_create_inner(nodes, link, enrichment, parent, &mut inserted).await
}

fn graph_create_inner<'a>(
    nodes: &'a dyn RowWriter,
    link: &'a dyn RowWriter,
    enrichment: &'a Enrichment,
    parent: &'a mut Row,
    inserted: &'a mut HashMap<String, Value>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send + 'a>> {
    Box::pin(async move {
        let association = enrichment
            .association
            .as_ref()
            .ok_or_else(|| DatasourceError::message("Missing association"))?;
        let parent_id = required(parent, &enrichment.source_property, &enrichment.destination_property)?;
        inserted.insert(node_key(parent)?, parent_id.clone());
        let related = children_rows(enrichment, parent, &nodes.schema())?;
        for child in related {
            let key = node_key(&child)?;
            let related_id = if let Some(existing) = inserted.get(&key).cloned() {
                existing
            } else {
                let mut created = nodes.create_row(child).await?;
                let related_id = required(&created, &enrichment.source_property, &enrichment.destination_property)?;
                inserted.insert(key, related_id.clone());
                graph_create_inner(nodes, link, enrichment, &mut created, inserted).await?;
                related_id
            };
            let mut edge = Row::new();
            edge.insert(association.parent.clone(), parent_id.clone());
            edge.insert(association.related.clone(), related_id);
            link.create_row(edge).await?;
        }
        Ok(())
    })
}

async fn update_children(writer: &dyn RowWriter, enrichment: &Enrichment, parent: &mut Row) -> Result<()> {
    let existing = load(writer, enrichment, parent).await?;
    let mut related = children_rows(enrichment, parent, &writer.schema())?;
    if enrichment.r#type == EnrichmentPropertyType::Dictionary {
        let key_name = enrichment.map_key()?;
        related.sort_by(|left, right| dict_key(left, key_name).cmp(&dict_key(right, key_name)));
    }
    for (source_name, related_key) in enrichment.pairs() {
        if let Some(key) = parent.cell(&source_name) {
            for child in &mut related {
                child.insert(related_key.clone(), key.clone());
            }
        }
    }
    let ids = writer.id_names();
    stamp_dictionary_identity(
        enrichment,
        &mut related,
        &existing,
        &ids,
        &writer.converted_properties(),
    )?;
    let keep: HashSet<String> = related.iter().filter_map(|child| child_key(child, &ids)).collect();
    let clause = children_where(writer, enrichment, parent);
    let by_parent = predicate(&clause);
    for child in existing.iter().filter(|child| {
        child_key(*child, &ids)
            .map(|key| !keep.contains(&key))
            .unwrap_or(true)
    }) {
        writer.delete_row(child.clone(), by_parent, None).await?;
    }
    for child in related {
        match child_key(&child, &ids) {
            Some(key) if existing.iter().any(|stored| child_key(stored, &ids) == Some(key.clone())) => {
                writer.update_row(child, None, None).await?;
            }
            _ => {
                writer.create_row(child).await?;
            }
        }
    }
    Ok(())
}

async fn update_linked(writer: &dyn RowWriter, enrichment: &Enrichment, parent: &Row) -> Result<()> {
    let association = enrichment
        .association
        .as_ref()
        .ok_or_else(|| DatasourceError::message("Missing association"))?;
    let parent_key = required(parent, &enrichment.source_property, &enrichment.destination_property)?;
    let existing = writer
        .read_where_rows(&Where::new(Operator::equals(
            association.parent.clone(),
            parent_key.clone(),
        )))
        .await?;
    let wanted = related_ids(parent, enrichment)?;
    let keep: HashSet<String> = wanted.iter().map(Value::wire_text).collect();
    for row in &existing {
        let id = row.cell(&association.related);
        if id
            .as_ref()
            .map(Value::wire_text)
            .is_some_and(|key| keep.contains(&key))
        {
            continue;
        }
        let related = id.unwrap_or(Value::Null);
        let clause = link_where(association, &parent_key, &related);
        writer.delete_row(row.clone(), Some(&clause), None).await?;
    }
    for id in wanted {
        if existing
            .iter()
            .any(|row| row.cell(&association.related).map(|value| value.wire_text()) == Some(id.wire_text()))
        {
            continue;
        }
        let mut row = Row::new();
        row.insert(association.parent.clone(), parent_key.clone());
        row.insert(association.related.clone(), id);
        writer.create_row(row).await?;
    }
    Ok(())
}

async fn delete_children(writer: &dyn RowWriter, enrichment: &Enrichment, parent: &Row) -> Result<()> {
    let existing = load(writer, enrichment, parent).await?;
    let clause = children_where(writer, enrichment, parent);
    let by_parent = predicate(&clause);
    for child in existing {
        writer.delete_row(child, by_parent, None).await?;
    }
    Ok(())
}

async fn delete_linked(writer: &dyn RowWriter, enrichment: &Enrichment, parent: &Row) -> Result<()> {
    let association = enrichment
        .association
        .clone()
        .ok_or_else(|| DatasourceError::message("Missing association"))?;
    let Some(parent_key) = parent.cell(&enrichment.source_property) else {
        return Ok(());
    };
    if parent_key == Value::Null {
        return Ok(());
    }
    let existing = writer
        .read_where_rows(&Where::new(Operator::equals(
            association.parent.clone(),
            parent_key.clone(),
        )))
        .await?;
    for row in existing {
        let related = row.cell(&association.related).unwrap_or(Value::Null);
        let clause = link_where(&association, &parent_key, &related);
        writer.delete_row(row, Some(&clause), None).await?;
    }
    Ok(())
}

async fn load(writer: &dyn RowWriter, enrichment: &Enrichment, parent: &Row) -> Result<Vec<Row>> {
    let Some(clause) = parent_match_where(parent, enrichment) else {
        return Ok(Vec::new());
    };
    writer.read_where_rows(&clause).await
}

fn children_where(writer: &dyn RowWriter, enrichment: &Enrichment, parent: &Row) -> Option<Where> {
    if !writer.id_names().is_empty() {
        return None;
    }
    parent_match_where(parent, enrichment)
}

fn parent_match_where(parent: &Row, enrichment: &Enrichment) -> Option<Where> {
    let mut pairs = Vec::new();
    for (source, related) in enrichment.pairs() {
        let value = parent.cell(&source).filter(|value| *value != Value::Null)?;
        pairs.push((related, value));
    }
    where_equals(pairs)
}

fn stamp_dictionary_identity(
    enrichment: &Enrichment,
    related: &mut [Row],
    existing: &[Row],
    ids: &[String],
    converted: &[String],
) -> Result<()> {
    if enrichment.r#type != EnrichmentPropertyType::Dictionary {
        return Ok(());
    }
    let key_name = enrichment.map_key()?;
    for child in related {
        if child_key(child, ids).is_some() {
            continue;
        }
        let key = dict_key(child, key_name);
        let Some(stored) = existing.iter().find(|row| dict_key(*row, key_name) == key) else {
            continue;
        };
        for name in identity_names(ids, converted) {
            if !ids.iter().any(|id| id == &name)
                && child.cell(&name).is_some_and(|cell| !missing(&cell))
            {
                continue;
            }
            if let Some(value) = stored.cell(&name) {
                child.insert(name, value);
            }
        }
    }
    Ok(())
}

fn identity_names(ids: &[String], converted: &[String]) -> Vec<String> {
    let mut names = ids.to_vec();
    for name in converted {
        if !names.iter().any(|existing| existing == name) {
            names.push(name.clone());
        }
    }
    names
}

fn child_key(child: &Row, ids: &[String]) -> Option<String> {
    if ids.is_empty()
        || ids.iter().any(|name| match child.cell(name) {
            Some(value) => matches!(value, Value::Null | Value::Int(0))
                || matches!(&value, Value::Text(text) if text.is_empty()),
            None => true,
        })
    {
        return None;
    }
    Some(
        ids.iter()
            .map(|name| child.cell(name).map(|value| value.wire_text()).unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\u{1f}"),
    )
}

pub(crate) async fn lookup_row(
    specs: &[PersistSpec],
    item: &mut Row,
    record: &mut Row,
    schema: &Schema,
    columns: &[(String, String)],
) -> Result<()> {
    for (source, mapped) in columns {
        if !record.get(source).is_some_and(|value| !missing(value)) {
            if let Some(value) = record.get(mapped).cloned().filter(|value| !missing(value)) {
                record.insert(source.clone(), value);
            }
        }
    }
    resolve_lookups(specs, item, record, schema).await?;
    for (source, mapped) in columns {
        if record.get(source).is_some_and(|value| !missing(value)) && mapped != source {
            record.remove(mapped);
        }
    }
    Ok(())
}

async fn resolve_lookups(specs: &[PersistSpec], item: &mut Row, record: &mut Row, schema: &Schema) -> Result<()> {
    for spec in specs {
        let enrichment = &spec.enrichment;
        if let (Some(related), true) = (
            enrichment.related_property.as_deref(),
            enrichment.association.is_some(),
        ) {
            resolve_linked(spec, item, related).await?;
        }
    }
    for spec in specs {
        let enrichment = &spec.enrichment;
        if enrichment.r#type != EnrichmentPropertyType::Object {
            continue;
        }
        if enrichment.association.is_some() || enrichment.related_property.is_some() {
            continue;
        }
        let id = item
            .payload(&enrichment.destination_property)
            .into_iter()
            .next()
            .and_then(|row| row.get(&enrichment.related_key).cloned())
            .filter(|value| !missing(value));
        match id {
            Some(id) => {
                record.insert(enrichment.source_property.clone(), id);
            }
            None if source_nullable(schema, &enrichment.source_property) => {
                record.insert(enrichment.source_property.clone(), Value::Null);
            }
            None => {}
        }
    }
    for spec in specs {
        let enrichment = &spec.enrichment;
        let Some(related) = enrichment.related_property.as_deref() else {
            continue;
        };
        if enrichment.association.is_some() {
            continue;
        }
        if enrichment.r#type != EnrichmentPropertyType::Object {
            continue;
        }
        let dest = &enrichment.destination_property;
        if record
            .get(&enrichment.source_property)
            .is_some_and(|value| !missing(value))
        {
            continue;
        }
        let Some(name) = record.get(dest).cloned().filter(|value| !missing(value)) else {
            if schema.columns.get(dest).is_some_and(|column| !column.nullable) {
                return Err(DatasourceError::message(format!("Unknown {dest}")));
            }
            continue;
        };
        let found = spec.lookup.lookup(related, name.clone(), &enrichment.related_key).await?;
        let id = found.filter(|value| !missing(value)).ok_or_else(|| {
            DatasourceError::message(format!("Unknown {dest} \"{}\"", name.wire_text()))
        })?;
        record.insert(enrichment.source_property.clone(), id);
    }
    Ok(())
}

async fn resolve_linked(spec: &PersistSpec, item: &mut Row, related: &str) -> Result<()> {
    let enrichment = &spec.enrichment;
    let needs_key = |row: &Row| !row.get(&enrichment.related_key).is_some_and(|value| !missing(value));
    let mut rows = item.payload(&enrichment.destination_property);
    let mut names = Vec::new();
    let mut seen = HashSet::new();
    for row in rows.iter().filter(|row| needs_key(row)) {
        if let Some(name) = row.get(related).cloned().filter(|value| !missing(value)) {
            if seen.insert(name.wire_text()) {
                names.push(name);
            }
        }
    }
    if names.is_empty() {
        return Ok(());
    }
    let found = spec.lookup.lookup_batch(related, &names, &enrichment.related_key).await?;
    let mut changed = false;
    for row in &mut rows {
        if !needs_key(row) {
            continue;
        }
        let Some(name) = row.get(related).cloned().filter(|value| !missing(value)) else {
            continue;
        };
        let id = found
            .get(&name.wire_text())
            .cloned()
            .filter(|value| !missing(value))
            .ok_or_else(|| {
                DatasourceError::message(format!(
                    "Unknown {} \"{}\"",
                    enrichment.destination_property,
                    name.wire_text()
                ))
            })?;
        row.insert(enrichment.related_key.clone(), id);
        changed = true;
    }
    if changed {
        item.set_payload(&enrichment.destination_property, rows)?;
    }
    Ok(())
}

fn source_nullable(schema: &Schema, name: &str) -> bool {
    schema.columns.get(name).is_some_and(|column| column.nullable)
}
