use crate::datasource_error::DatasourceError;
use crate::entity::Entity;
use crate::enrichment::Enrichment;
use crate::enrichment_property_type::EnrichmentPropertyType;
use crate::enrichment_selection::EnrichmentSelection;
use crate::readonly_enrichment_strategy::{
    distinct_keys, group, key_of, match_key, row_match_key, shape_dictionary_rows, source_at,
    DEFAULT_FILL_BATCH_SIZE,
};
use crate::repository::{to_stored, IReadonlyRepository};
use crate::result::Result;
use crate::row::Row;
use crate::row_source::{RowMatch, RowSource, ViaRows};
use crate::value::Value;
use crate::{Operator, Where};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub(crate) enum SpecKind {
    Level { batch: usize },
    HashSet { batch: usize },
    Tree,
    Graph,
    Linked { batch: usize },
}

pub(crate) struct ChildSpec {
    pub enrichment: Enrichment,
    pub via: Arc<dyn RowSource>,
    pub link: Option<Arc<dyn RowSource>>,
    pub kind: SpecKind,
    pub payload: bool,
}

impl Clone for ChildSpec {
    fn clone(&self) -> Self {
        Self {
            enrichment: self.enrichment.clone(),
            via: Arc::clone(&self.via),
            link: self.link.clone(),
            kind: self.kind,
            payload: self.payload,
        }
    }
}

impl ChildSpec {
    pub(crate) fn from_match(enrichment: Enrichment, via: Arc<dyn RowSource>, kind: RowMatch) -> Self {
        let (kind, link) = match kind {
            RowMatch::Custom => (SpecKind::Level { batch: DEFAULT_FILL_BATCH_SIZE }, None),
            RowMatch::Level { batch } => (SpecKind::Level { batch }, None),
            RowMatch::HashSet { batch } => (SpecKind::HashSet { batch }, None),
            RowMatch::Tree => (SpecKind::Tree, None),
            RowMatch::Graph { link } => (SpecKind::Graph, Some(link)),
        };
        Self::new(enrichment, via, link, kind)
    }

    pub(crate) fn linked(
        enrichment: Enrichment,
        via: Arc<dyn RowSource>,
        link: Arc<dyn RowSource>,
        batch: usize,
    ) -> Self {
        Self::new(enrichment, via, Some(link), SpecKind::Linked { batch })
    }

    fn new(
        enrichment: Enrichment,
        via: Arc<dyn RowSource>,
        link: Option<Arc<dyn RowSource>>,
        kind: SpecKind,
    ) -> Self {
        let payload = match kind {
            SpecKind::Tree | SpecKind::Graph | SpecKind::Linked { .. } => true,
            SpecKind::Level { .. } | SpecKind::HashSet { .. } => {
                enrichment.r#type != EnrichmentPropertyType::Object || enrichment.related_property.is_none()
            }
        };
        Self {
            enrichment,
            via,
            link,
            kind,
            payload,
        }
    }

    fn selected(&self, selection: Option<&EnrichmentSelection>) -> bool {
        selection
            .map(|chosen| chosen.includes(&self.enrichment.destination_property))
            .unwrap_or(true)
    }
}

pub(crate) fn builtin_kind(kind: RowMatch, batch: usize) -> RowMatch {
    match kind {
        RowMatch::Custom => RowMatch::Level { batch },
        kind => kind,
    }
}

/// Converts the parents, runs the shared matcher, and copies the filled child back.
/// The matcher itself is not generic, so this stays a convert-and-copy.
pub(crate) async fn apply_builtin<T: Entity, R: Entity>(
    kind: RowMatch,
    via: Arc<dyn IReadonlyRepository<R>>,
    enrichment: &Enrichment,
    parents: &mut Vec<T>,
    sources: Option<&[Option<Row>]>,
) -> Result<()> {
    let mut rows = Vec::with_capacity(parents.len());
    for parent in parents.iter() {
        rows.push(to_stored(parent)?);
    }
    let spec = ChildSpec::from_match(enrichment.clone(), Arc::new(ViaRows { via }), kind);
    let name = &enrichment.destination_property;
    if matches!(spec.kind, SpecKind::Tree) {
        let ids = tree_fill(spec.via.as_ref(), enrichment, &mut rows, sources).await?;
        for (parent, row) in parents.iter_mut().zip(&rows) {
            parent.set_payload(name, row.payload(name))?;
        }
        parents.retain(|parent| row_match_key(parent, enrichment).is_none_or(|key| !ids.contains(&key)));
        return Ok(());
    }
    let before: Vec<Option<Value>> = rows.iter().map(|row| row.get(name).cloned()).collect();
    match_children(std::slice::from_ref(&spec), &mut rows, sources, None).await?;
    for (index, parent) in parents.iter_mut().enumerate() {
        let now = rows[index].get(name).cloned();
        if now == before[index] {
            continue;
        }
        if spec.payload {
            parent.set_payload(name, rows[index].payload(name))?;
        } else if let Some(cell) = now {
            parent.set_cell(name, cell)?;
        }
    }
    Ok(())
}

#[inline(never)]
pub(crate) async fn match_children(
    specs: &[ChildSpec],
    parents: &mut Vec<Row>,
    sources: Option<&[Option<Row>]>,
    selection: Option<&EnrichmentSelection>,
) -> Result<()> {
    for spec in specs {
        if !spec.selected(selection) {
            continue;
        }
        apply_spec(spec, parents, sources).await?;
    }
    Ok(())
}

pub(crate) fn payload_names(specs: &[ChildSpec], selection: Option<&EnrichmentSelection>) -> Vec<String> {
    specs
        .iter()
        .filter(|spec| spec.payload && spec.selected(selection))
        .map(|spec| spec.enrichment.destination_property.clone())
        .collect()
}

async fn apply_spec(spec: &ChildSpec, parents: &mut Vec<Row>, sources: Option<&[Option<Row>]>) -> Result<()> {
    let enrichment = &spec.enrichment;
    match spec.kind {
        SpecKind::Level { batch } => match enrichment.r#type {
            EnrichmentPropertyType::List => level_list(spec.via.as_ref(), enrichment, parents, sources, batch).await,
            EnrichmentPropertyType::Dictionary => {
                level_dictionary(spec.via.as_ref(), enrichment, parents, sources, batch).await
            }
            EnrichmentPropertyType::Object => level_object(spec.via.as_ref(), enrichment, parents, sources, batch).await,
            EnrichmentPropertyType::Custom => unsupported(enrichment),
        },
        SpecKind::HashSet { batch } => match enrichment.r#type {
            EnrichmentPropertyType::List => hash_list(spec.via.as_ref(), enrichment, parents, sources).await,
            EnrichmentPropertyType::Object => hash_object(spec.via.as_ref(), enrichment, parents, sources).await,
            EnrichmentPropertyType::Dictionary => {
                level_dictionary(spec.via.as_ref(), enrichment, parents, sources, batch).await
            }
            EnrichmentPropertyType::Custom => unsupported(enrichment),
        },
        SpecKind::Tree => tree_match(spec.via.as_ref(), enrichment, parents, sources).await,
        SpecKind::Graph => {
            let link = spec
                .link
                .as_ref()
                .ok_or_else(|| DatasourceError::message("Missing association"))?;
            graph_match(spec.via.as_ref(), link.as_ref(), enrichment, parents, sources).await
        }
        SpecKind::Linked { batch } => {
            let link = spec
                .link
                .as_ref()
                .ok_or_else(|| DatasourceError::message("Missing association"))?;
            linked_match(spec.via.as_ref(), link.as_ref(), enrichment, parents, sources, batch).await
        }
    }
}

fn unsupported(enrichment: &Enrichment) -> Result<()> {
    Err(DatasourceError::message(format!(
        "Unsupported enrichment type \"{:?}\"",
        enrichment.r#type
    )))
}

async fn load_by_keys(via: &dyn RowSource, column: &str, keys: &[Value], batch_size: usize) -> Result<Vec<Row>> {
    let mut related = Vec::new();
    if keys.is_empty() {
        return Ok(related);
    }
    for chunk in keys.chunks(batch_size.max(1)) {
        let loaded = via
            .read_where_rows(&Where::new(Operator::in_list(column.to_string(), chunk.to_vec())))
            .await?;
        related.extend(loaded);
    }
    Ok(related)
}

async fn level_list(
    via: &dyn RowSource,
    enrichment: &Enrichment,
    parents: &mut [Row],
    sources: Option<&[Option<Row>]>,
    batch: usize,
) -> Result<()> {
    let index = group(
        load_by_keys(via, &enrichment.related_key, &distinct_keys(parents, sources, enrichment), batch).await?,
        enrichment,
    );
    for (index_i, parent) in parents.iter_mut().enumerate() {
        let Some(cache_key) = match_key(parent, enrichment, source_at(sources, index_i)) else {
            continue;
        };
        let related = index.get(&cache_key).cloned().unwrap_or_default();
        parent.set_payload(&enrichment.destination_property, related)?;
    }
    Ok(())
}

async fn level_dictionary(
    via: &dyn RowSource,
    enrichment: &Enrichment,
    parents: &mut [Row],
    sources: Option<&[Option<Row>]>,
    batch: usize,
) -> Result<()> {
    let schema = via.schema();
    let index = group(
        load_by_keys(via, &enrichment.related_key, &distinct_keys(parents, sources, enrichment), batch).await?,
        enrichment,
    );
    for (index_i, parent) in parents.iter_mut().enumerate() {
        let Some(cache_key) = match_key(parent, enrichment, source_at(sources, index_i)) else {
            continue;
        };
        let related = index.get(&cache_key).cloned().unwrap_or_default();
        let rows = shape_dictionary_rows(related, enrichment, &schema)?;
        parent.set_payload(&enrichment.destination_property, rows)?;
    }
    Ok(())
}

async fn level_object(
    via: &dyn RowSource,
    enrichment: &Enrichment,
    parents: &mut [Row],
    sources: Option<&[Option<Row>]>,
    batch: usize,
) -> Result<()> {
    let loaded = load_by_keys(
        via,
        &enrichment.related_key,
        &distinct_keys(parents, sources, enrichment),
        batch,
    )
    .await?;
    let mut index = HashMap::new();
    for related in loaded {
        if let Some(cache_key) = row_match_key(&related, enrichment) {
            index.entry(cache_key).or_insert(related);
        }
    }
    for (index_i, parent) in parents.iter_mut().enumerate() {
        let Some(cache_key) = match_key(parent, enrichment, source_at(sources, index_i)) else {
            continue;
        };
        let Some(related) = index.get(&cache_key).cloned() else {
            continue;
        };
        assign_object(parent, enrichment, related)?;
    }
    Ok(())
}

async fn hash_list(
    via: &dyn RowSource,
    enrichment: &Enrichment,
    parents: &mut [Row],
    sources: Option<&[Option<Row>]>,
) -> Result<()> {
    let keys = distinct_keys(parents, sources, enrichment);
    if keys.is_empty() {
        return Ok(());
    }
    let loaded = via
        .read_where_rows(&Where::new(Operator::in_list(enrichment.related_key.clone(), keys)))
        .await?;
    let index = group(loaded, enrichment);
    for (index_i, parent) in parents.iter_mut().enumerate() {
        let Some(cache_key) = match_key(parent, enrichment, source_at(sources, index_i)) else {
            continue;
        };
        let related = index.get(&cache_key).cloned().unwrap_or_default();
        parent.set_payload(&enrichment.destination_property, related)?;
    }
    Ok(())
}

async fn hash_object(
    via: &dyn RowSource,
    enrichment: &Enrichment,
    parents: &mut [Row],
    sources: Option<&[Option<Row>]>,
) -> Result<()> {
    let keys = distinct_keys(parents, sources, enrichment);
    if keys.is_empty() {
        return Ok(());
    }
    let loaded = via
        .read_where_rows(&Where::new(Operator::in_list(enrichment.related_key.clone(), keys)))
        .await?;
    let mut index = HashMap::new();
    for related in loaded {
        if let Some(cache_key) = row_match_key(&related, enrichment) {
            index.insert(cache_key, related);
        }
    }
    for (index_i, parent) in parents.iter_mut().enumerate() {
        let Some(cache_key) = match_key(parent, enrichment, source_at(sources, index_i)) else {
            continue;
        };
        let Some(related) = index.get(&cache_key).cloned() else {
            continue;
        };
        assign_object(parent, enrichment, related)?;
    }
    Ok(())
}

fn assign_object(parent: &mut Row, enrichment: &Enrichment, related: Row) -> Result<()> {
    match enrichment.related_property.as_deref() {
        Some(select) => {
            if let Some(cell) = related.cell(select) {
                parent.set_cell(&enrichment.destination_property, cell)?;
            }
            Ok(())
        }
        None => parent.set_payload(&enrichment.destination_property, vec![related]),
    }
}

pub(crate) async fn tree_match(
    via: &dyn RowSource,
    enrichment: &Enrichment,
    parents: &mut Vec<Row>,
    sources: Option<&[Option<Row>]>,
) -> Result<()> {
    let ids = tree_fill(via, enrichment, parents, sources).await?;
    parents.retain(|parent| row_match_key(parent, enrichment).is_none_or(|parent_key| !ids.contains(&parent_key)));
    Ok(())
}

#[inline(never)]
async fn tree_fill(
    via: &dyn RowSource,
    enrichment: &Enrichment,
    parents: &mut [Row],
    sources: Option<&[Option<Row>]>,
) -> Result<HashSet<String>> {
    let rows = via.read_all_rows().await?;
    let mut index: HashMap<String, Vec<Row>> = HashMap::new();
    for item in rows {
        if let Some(parent_key) = row_match_key(&item, enrichment) {
            index.entry(parent_key).or_default().push(item);
        }
    }
    let mut ids = HashSet::new();
    for (offset, parent) in parents.iter_mut().enumerate() {
        attach_tree(parent, enrichment, &index, &mut HashSet::new(), source_at(sources, offset))?;
        if let Some(id) = match_key(parent, enrichment, source_at(sources, offset)) {
            ids.insert(id);
        }
    }
    Ok(ids)
}

fn attach_tree(
    parent: &mut Row,
    enrichment: &Enrichment,
    index: &HashMap<String, Vec<Row>>,
    path: &mut HashSet<String>,
    source: Option<&Row>,
) -> Result<()> {
    let Some(id) = match_key(parent, enrichment, source) else {
        parent.set_payload(&enrichment.destination_property, Vec::new())?;
        return Ok(());
    };
    path.insert(id.clone());
    let children = nest_tree(id.clone(), enrichment, index, path)?;
    path.remove(&id);
    parent.set_payload(&enrichment.destination_property, children)
}

fn nest_tree(
    id: String,
    enrichment: &Enrichment,
    index: &HashMap<String, Vec<Row>>,
    path: &mut HashSet<String>,
) -> Result<Vec<Row>> {
    let mut children = Vec::new();
    for child in index.get(&id).cloned().unwrap_or_default() {
        let Some(child_id) = match_key(&child, enrichment, None) else {
            continue;
        };
        if path.contains(&child_id) {
            continue;
        }
        let mut copy = child;
        copy.set_payload(&enrichment.destination_property, Vec::new())?;
        path.insert(child_id.clone());
        let nested = nest_tree(child_id.clone(), enrichment, index, path)?;
        path.remove(&child_id);
        copy.set_payload(&enrichment.destination_property, nested)?;
        children.push(copy);
    }
    Ok(children)
}

pub(crate) async fn graph_match(
    via: &dyn RowSource,
    link: &dyn RowSource,
    enrichment: &Enrichment,
    parents: &mut [Row],
    sources: Option<&[Option<Row>]>,
) -> Result<()> {
    let association = enrichment
        .association
        .as_ref()
        .ok_or_else(|| DatasourceError::message("Missing association"))?;
    let loaded = via.read_all_rows().await?;
    let mut nodes = HashMap::new();
    for item in loaded {
        if let Some(id) = match_key(&item, enrichment, None) {
            nodes.insert(id, item);
        }
    }
    let edges = link.read_all_rows().await?;
    let mut outgoing: HashMap<String, Vec<String>> = HashMap::new();
    for edge in edges {
        let Some(from) = edge.cell(&association.parent) else {
            continue;
        };
        let Some(to) = edge.cell(&association.related) else {
            continue;
        };
        outgoing.entry(key_of(&from)).or_default().push(key_of(&to));
    }
    let mut filled = HashSet::new();
    for (offset, parent) in parents.iter_mut().enumerate() {
        let Some(id) = match_key(parent, enrichment, source_at(sources, offset)) else {
            parent.set_payload(&enrichment.destination_property, Vec::new())?;
            continue;
        };
        filled.insert(id.clone());
        let related = walk_graph(
            &id,
            enrichment,
            &nodes,
            &outgoing,
            &mut HashSet::from([id.clone()]),
            &mut filled,
        )?;
        parent.set_payload(&enrichment.destination_property, related)?;
    }
    Ok(())
}

fn walk_graph(
    from: &str,
    enrichment: &Enrichment,
    nodes: &HashMap<String, Row>,
    outgoing: &HashMap<String, Vec<String>>,
    path: &mut HashSet<String>,
    filled: &mut HashSet<String>,
) -> Result<Vec<Row>> {
    let mut edges = Vec::new();
    for to in outgoing.get(from).cloned().unwrap_or_default() {
        if path.contains(&to) {
            continue;
        }
        let Some(node) = nodes.get(&to) else {
            continue;
        };
        let first = filled.insert(to.clone());
        let mut copy = node.clone();
        copy.set_payload(&enrichment.destination_property, Vec::new())?;
        if first {
            path.insert(to.clone());
            let nested = walk_graph(&to, enrichment, nodes, outgoing, path, filled)?;
            path.remove(&to);
            copy.set_payload(&enrichment.destination_property, nested)?;
        }
        edges.push(copy);
    }
    Ok(edges)
}

pub(crate) async fn linked_match(
    via: &dyn RowSource,
    link: &dyn RowSource,
    enrichment: &Enrichment,
    parents: &mut [Row],
    sources: Option<&[Option<Row>]>,
    batch: usize,
) -> Result<()> {
    let association = enrichment
        .association
        .as_ref()
        .ok_or_else(|| DatasourceError::message("Missing association"))?;
    let parent_keys = distinct_keys(parents, sources, enrichment);
    let links = load_by_keys(link, &association.parent, &parent_keys, batch).await?;
    let mut related_ids = Vec::new();
    let mut seen = HashSet::new();
    for row in &links {
        let Some(id) = row.cell(&association.related) else {
            continue;
        };
        if seen.insert(key_of(&id)) {
            related_ids.push(id);
        }
    }
    let mut related_by_id = HashMap::new();
    for item in load_by_keys(via, &enrichment.related_key, &related_ids, batch).await? {
        if let Some(id) = item.cell(&enrichment.related_key) {
            related_by_id.entry(key_of(&id)).or_insert(item);
        }
    }
    let mut links_by_parent: HashMap<String, Vec<Row>> = HashMap::new();
    for row in links {
        let Some(parent_key) = row.cell(&association.parent) else {
            continue;
        };
        links_by_parent.entry(key_of(&parent_key)).or_default().push(row);
    }
    for (index, parent) in parents.iter_mut().enumerate() {
        let Some(key) = crate::readonly_enrichment_strategy::source_key_of(
            parent,
            &enrichment.source_property,
            source_at(sources, index),
        ) else {
            continue;
        };
        let mut related = Vec::new();
        if let Some(rows) = links_by_parent.get(&key_of(&key)) {
            for row in rows {
                let Some(id) = row.cell(&association.related) else {
                    continue;
                };
                if let Some(entity) = related_by_id.get(&key_of(&id)).cloned() {
                    related.push(entity);
                }
            }
        }
        parent.set_payload(&enrichment.destination_property, related)?;
    }
    Ok(())
}
