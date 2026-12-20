use crate::create_enrichment_strategy::{missing, CreateEnrichmentStrategy};
use crate::datasource_error::DatasourceError;
use crate::batch_delete_enrichment_strategy::BatchDeleteEnrichmentStrategy;
use crate::batch_update_enrichment_strategy::BatchUpdateEnrichmentStrategy;
use crate::default_create_enrichment_strategy::DefaultCreateEnrichmentStrategy;
use crate::delete_enrichment_strategy::DeleteEnrichmentStrategy;
use crate::enrichment::Enrichment;
use crate::entity::Entity;
use crate::repository_tree::RepositoryTree;
use crate::result::Result;
use crate::row::Row;
use crate::stored_enrichment::StoredEnrichment;
use crate::update_enrichment_strategy::UpdateEnrichmentStrategy;
use crate::value::Value;
use crate::graph_create_enrichment_strategy::GraphCreateEnrichmentStrategy;
use crate::row_source::RowWriter;
use crate::tree_create_enrichment_strategy::TreeCreateEnrichmentStrategy;
use crate::write_enrichment_strategy::{WriteEnrichmentStrategy, WriteKind};
use crate::write_mode::WriteMode;
use async_trait::async_trait;
use std::any::Any;
use std::collections::HashSet;
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::Arc;

pub struct DefaultWriteEnrichmentStrategy<T: Entity = Row> {
    create: Arc<dyn CreateEnrichmentStrategy<T>>,
    delete: Arc<dyn DeleteEnrichmentStrategy<T>>,
    update: Arc<dyn UpdateEnrichmentStrategy<T>>,
    skip_unloaded: bool,
    use_transaction: bool,
    kind: WriteKind,
    entity: PhantomData<T>,
}

impl<T: Entity> DefaultWriteEnrichmentStrategy<T> {
    pub fn new(
        delete: Option<Arc<dyn DeleteEnrichmentStrategy<T>>>,
        update: Option<Arc<dyn UpdateEnrichmentStrategy<T>>>,
        create: Option<Arc<dyn CreateEnrichmentStrategy<T>>>,
        use_transaction: bool,
    ) -> Self {
        let kind = write_kind(&delete, &update, &create);
        Self {
            create: create.unwrap_or_else(|| Arc::new(DefaultCreateEnrichmentStrategy)),
            delete: delete.unwrap_or_else(|| Arc::new(BatchDeleteEnrichmentStrategy)),
            update: update.unwrap_or_else(|| Arc::new(BatchUpdateEnrichmentStrategy)),
            skip_unloaded: false,
            use_transaction,
            kind,
            entity: PhantomData,
        }
    }

    pub fn lazy(
        delete: Option<Arc<dyn DeleteEnrichmentStrategy<T>>>,
        update: Option<Arc<dyn UpdateEnrichmentStrategy<T>>>,
        create: Option<Arc<dyn CreateEnrichmentStrategy<T>>>,
        use_transaction: bool,
    ) -> Self {
        Self {
            skip_unloaded: true,
            ..Self::new(delete, update, create, use_transaction)
        }
    }
}

impl<T: Entity> DefaultWriteEnrichmentStrategy<T> {
    pub(crate) fn graph_writer(&self) -> Option<Arc<dyn RowWriter>> {
        self.create
            .as_any()
            .downcast_ref::<GraphCreateEnrichmentStrategy>()
            .map(GraphCreateEnrichmentStrategy::link)
    }
}

fn write_kind<T: Entity>(
    delete: &Option<Arc<dyn DeleteEnrichmentStrategy<T>>>,
    update: &Option<Arc<dyn UpdateEnrichmentStrategy<T>>>,
    create: &Option<Arc<dyn CreateEnrichmentStrategy<T>>>,
) -> WriteKind {
    if delete.is_some() || update.is_some() {
        return WriteKind::Custom;
    }
    match create {
        Some(create) if create.as_any().downcast_ref::<TreeCreateEnrichmentStrategy>().is_some() => {
            WriteKind::Tree
        }
        Some(create) if create.as_any().downcast_ref::<GraphCreateEnrichmentStrategy>().is_some() => {
            WriteKind::Graph
        }
        Some(_) => WriteKind::Custom,
        None => WriteKind::Shared,
    }
}

impl<T: Entity> Default for DefaultWriteEnrichmentStrategy<T> {
    fn default() -> Self {
        Self::new(None, None, None, false)
    }
}

#[async_trait]
impl<T: Entity> WriteEnrichmentStrategy<T> for DefaultWriteEnrichmentStrategy<T> {
    fn use_transaction(&self) -> bool {
        self.use_transaction
    }

    fn write_kind(&self) -> WriteKind {
        self.kind
    }

    fn skip_unloaded(&self) -> bool {
        self.skip_unloaded
    }

    fn as_write_any(&self) -> Option<&dyn Any> {
        Some(self)
    }

    async fn resolve_lookups(
        &self,
        tree: &RepositoryTree<T>,
        items: &mut [T],
        record: &mut Row,
        schema: &crate::schema::Schema,
    ) -> Result<()> {
        let entries = tree.parent.enrichments.lock().expect("enrichments").clone();
        crate::create_enrichment_strategy::resolve_lookups(&entries, items, record, schema).await
    }

    fn mapped_sources(
        &self,
        tree: &RepositoryTree<T>,
        column: &dyn Fn(&str) -> String,
    ) -> Vec<(String, String)> {
        let entries = tree.parent.enrichments.lock().expect("enrichments");
        crate::create_enrichment_strategy::mapped_sources(&entries, column)
    }

    async fn lookup(
        &self,
        tree: &RepositoryTree<T>,
        items: &mut [T],
        record: &mut Row,
        schema: &crate::schema::Schema,
        columns: Vec<(String, String)>,
    ) -> Result<()> {
        let entries = tree.parent.enrichments.lock().expect("enrichments").clone();
        crate::create_enrichment_strategy::lookup(&entries, items, record, schema, &columns).await
    }

    fn sources(
        &self,
        tree: &RepositoryTree<T>,
        column: &dyn Fn(&str) -> String,
    ) -> HashSet<String> {
        let entries = tree.parent.enrichments.lock().expect("enrichments");
        crate::create_enrichment_strategy::sources(&entries, column)
    }

    fn destination(&self, tree: &RepositoryTree<T>, name: &str) -> bool {
        let entries = tree.parent.enrichments.lock().expect("enrichments");
        crate::create_enrichment_strategy::destination(&entries, name)
    }

    async fn persist(
        &self,
        tree: &RepositoryTree<T>,
        items: &mut [T],
        mode: WriteMode,
    ) -> Result<()> {
        let entries = tree.parent.enrichments.lock().expect("enrichments").clone();
        self.walk(&entries, items, mode).await
    }

    async fn persist_bulk(
        &self,
        tree: &RepositoryTree<T>,
        items: &mut [T],
        mode: WriteMode,
    ) -> Result<()> {
        if mode == WriteMode::Delete {
            return self.persist(tree, items, mode).await;
        }
        let entries = tree.parent.enrichments.lock().expect("enrichments").clone();
        self.walk_bulk(&entries, items, mode).await
    }
}

impl<T: Entity> DefaultWriteEnrichmentStrategy<T> {
    fn walk<'a>(
        &'a self,
        entries: &'a [StoredEnrichment<T>],
        parents: &'a mut [T],
        mode: WriteMode,
    ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            for entry in entries {
                self.persist_entry(entry, parents, mode).await?;
            }
            Ok(())
        })
    }

    fn walk_bulk<'a>(
        &'a self,
        entries: &'a [StoredEnrichment<T>],
        parents: &'a mut [T],
        mode: WriteMode,
    ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            for entry in entries {
                self.persist_entry_bulk(entry, parents, mode).await?;
            }
            Ok(())
        })
    }

    fn persist_entry_bulk<'a>(
        &'a self,
        entry: &'a StoredEnrichment<T>,
        parents: &'a mut [T],
        mode: WriteMode,
    ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            let enrichment = &entry.enrichment;
            if matches!(enrichment.r#type, crate::EnrichmentPropertyType::Custom) {
                return Err(DatasourceError::message(format!(
                    "Unsupported enrichment type \"{:?}\"",
                    enrichment.r#type
                )));
            }
            if enrichment.association.is_some() {
                if let Some(link) = &entry.link {
                    if mode == WriteMode::Update {
                        if let Some(writer) = link.row_writer() {
                            let mut active: Vec<&mut T> = parents
                                .iter_mut()
                                .filter(|parent| {
                                    !self.skip(parent, &enrichment.destination_property, mode)
                                })
                                .collect();
                            return self
                                .update
                                .update_linked_batch(writer, enrichment, &mut active)
                                .await;
                        }
                    }
                    for parent in parents.iter_mut() {
                        if self.skip(parent, &enrichment.destination_property, mode) {
                            continue;
                        }
                        link.write(enrichment, parent, mode).await?;
                    }
                }
                return Ok(());
            }
            if enrichment.r#type == crate::EnrichmentPropertyType::List
                && enrichment.related_property.is_some()
            {
                return Ok(());
            }
            if enrichment.r#type != crate::EnrichmentPropertyType::List
                && enrichment.r#type != crate::EnrichmentPropertyType::Dictionary
            {
                return Ok(());
            }
            let mut children = Vec::new();
            let mut chunks = Vec::new();
            for parent in parents.iter() {
                if self.skip(parent, &enrichment.destination_property, mode) {
                    chunks.push(None);
                    continue;
                }
                let rows = collect_children(parent, enrichment)?;
                chunks.push(Some(rows.len()));
                children.extend(rows);
            }
            if children.is_empty() {
                return Ok(());
            }
            let persist = entry.persist.as_ref().ok_or_else(|| {
                DatasourceError::message(format!(
                    "Deep write requires a CRUD repository for \"{}\"",
                    enrichment.destination_property
                ))
            })?;
            if let Some(bulk) = persist.persist_bulk() {
                match mode {
                    WriteMode::Create => {
                        children = bulk.create_bulk(&mut children).await?;
                    }
                    WriteMode::Update => {
                        bulk.update_bulk(&children, None).await?;
                    }
                    WriteMode::Delete => return Ok(()),
                }
                let mut at = 0;
                for (parent, chunk) in parents.iter_mut().zip(chunks) {
                    let Some(count) = chunk else { continue };
                    parent.set_payload(
                        &enrichment.destination_property,
                        children[at..at + count].to_vec(),
                    )?;
                    at += count;
                }
                return Ok(());
            }
            if mode == WriteMode::Update {
                if let Some(writer) = persist.row_writer() {
                    let mut active: Vec<&mut T> = parents
                        .iter_mut()
                        .filter(|parent| {
                            !self.skip(parent, &enrichment.destination_property, mode)
                        })
                        .collect();
                    return self
                        .update
                        .update_children_batch(writer, enrichment, &mut active)
                        .await;
                }
            }
            for parent in parents.iter_mut() {
                if self.skip(parent, &enrichment.destination_property, mode) {
                    continue;
                }
                persist.write(enrichment, parent, mode).await?;
            }
            Ok(())
        })
    }

    fn persist_entry<'a>(
        &'a self,
        entry: &'a StoredEnrichment<T>,
        parents: &'a mut [T],
        mode: WriteMode,
    ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            let enrichment = &entry.enrichment;
            if matches!(enrichment.r#type, crate::EnrichmentPropertyType::Custom) {
                return Err(DatasourceError::message(format!(
                    "Unsupported enrichment type \"{:?}\"",
                    enrichment.r#type
                )));
            }
            if enrichment.association.is_some() {
                if let Some(link) = entry.link.as_ref() {
                    if let Some(writer) = link.row_writer() {
                        let mut active: Vec<&mut T> = parents
                            .iter_mut()
                            .filter(|parent| {
                                !self.skip(parent, &enrichment.destination_property, mode)
                            })
                            .collect();
                        match mode {
                            WriteMode::Create => {
                                for parent in active.iter_mut() {
                                    self.create
                                        .create_linked(writer.clone(), enrichment, parent)
                                        .await?;
                                }
                            }
                            WriteMode::Update => {
                                self.update
                                    .update_linked_batch(writer, enrichment, &mut active)
                                    .await?
                            }
                            WriteMode::Delete => {
                                let view: Vec<&T> =
                                    active.iter().map(|parent| &**parent).collect();
                                self.delete
                                    .delete_linked_batch(writer, enrichment, &view)
                                    .await?
                            }
                        }
                    } else {
                        for parent in parents.iter_mut() {
                            if self.skip(parent, &enrichment.destination_property, mode) {
                                continue;
                            }
                            link.write(enrichment, parent, mode).await?;
                        }
                    }
                    return Ok(());
                }
            }
            if enrichment.r#type == crate::EnrichmentPropertyType::List
                && enrichment.related_property.is_some()
            {
                return Ok(());
            }
            if enrichment.r#type != crate::EnrichmentPropertyType::List
                && enrichment.r#type != crate::EnrichmentPropertyType::Dictionary
            {
                return Ok(());
            }
            let persist = entry.persist.as_ref().ok_or_else(|| {
                DatasourceError::message(format!(
                    "Deep write requires a CRUD repository for \"{}\"",
                    enrichment.destination_property
                ))
            })?;
            if let Some(writer) = persist.row_writer() {
                let mut active: Vec<&mut T> = parents
                    .iter_mut()
                    .filter(|parent| !self.skip(parent, &enrichment.destination_property, mode))
                    .collect();
                match mode {
                    WriteMode::Create => {
                        for parent in active.iter_mut() {
                            self.create
                                .create_children(writer.clone(), enrichment, parent)
                                .await?;
                        }
                    }
                    WriteMode::Update => {
                        self.update
                            .update_children_batch(writer, enrichment, &mut active)
                            .await?
                    }
                    WriteMode::Delete => {
                        let view: Vec<&T> = active.iter().map(|parent| &**parent).collect();
                        self.delete
                            .delete_children_batch(writer, enrichment, &view, self)
                            .await?
                    }
                }
                return Ok(());
            }
            for parent in parents.iter_mut() {
                if self.skip(parent, &enrichment.destination_property, mode) {
                    continue;
                }
                if mode == WriteMode::Create {
                    persist
                        .write_create(self.create.as_ref(), enrichment, parent)
                        .await?;
                } else {
                    persist.write(enrichment, parent, mode).await?;
                }
            }
            Ok(())
        })
    }

    fn skip(&self, parent: &T, into: &str, mode: WriteMode) -> bool {
        self.skip_unloaded && mode != WriteMode::Delete && !parent.has(into)
    }
}

#[async_trait]
impl<T: Entity> crate::delete_nested::DeleteNested for DefaultWriteEnrichmentStrategy<T> {
    async fn delete_nested(&self, _rows: &mut [Row]) -> Result<()> {
        Ok(())
    }
}

pub(crate) fn related_ids<T: Entity>(parent: &T, enrichment: &Enrichment) -> Result<Vec<Value>> {
    let mut ids = Vec::new();
    let mut seen = HashSet::new();
    for related in parent.payload(&enrichment.destination_property) {
        let id = related
            .get(&enrichment.related_key)
            .cloned()
            .ok_or_else(|| {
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

pub(crate) fn collect_children<T: Entity>(parent: &T, enrichment: &Enrichment) -> Result<Vec<Row>> {
    let mut related = parent.payload(&enrichment.destination_property);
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

pub(crate) fn required<T: Entity>(parent: &T, name: &str, into: &str) -> Result<Value> {
    parent
        .cell(name)
        .filter(|value| !missing(value))
        .ok_or_else(|| DatasourceError::message(format!("{into} requires \"{name}\"")))
}

pub fn decode_rows(value: Option<&Value>) -> Vec<Row> {
    match value {
        Some(Value::Rows(rows)) => rows.clone(),
        _ => Vec::new(),
    }
}

pub fn encode_rows(rows: &[Row]) -> Value {
    Value::Rows(rows.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::converters::{RowTypeConverter, TypeConverter};
    use crate::crud_repository::CRUDRepository;
    use crate::enrichment_property_type::EnrichmentPropertyType;
    use crate::schema::{Schema, SchemaColumn};
    use std::collections::HashMap;
    use uuid::Uuid;

    struct Flag;

    impl TypeConverter<Value, Value> for Flag {
        fn convert(&self, from: &Value) -> Result<Value> {
            Ok(Value::Bool(matches!(from, Value::Int(1))))
        }

        fn reverse_convert(&self, to: &Value) -> Result<Value> {
            Ok(to.clone())
        }
    }

    struct FlagToLong;

    impl TypeConverter<Value, Value> for FlagToLong {
        fn convert(&self, from: &Value) -> Result<Value> {
            Ok(Value::Int(if matches!(from, Value::Bool(true)) { 1 } else { 0 }))
        }

        fn reverse_convert(&self, to: &Value) -> Result<Value> {
            Ok(to.clone())
        }
    }

    struct UuidText;

    impl TypeConverter<Value, Value> for UuidText {
        fn convert(&self, from: &Value) -> Result<Value> {
            Ok(match from {
                Value::Uuid(id) => Value::Text(id.to_string()),
                other => other.clone(),
            })
        }

        fn reverse_convert(&self, to: &Value) -> Result<Value> {
            Ok(to.clone())
        }
    }

    #[tokio::test]
    async fn lookup_row_converts_uuid_and_boolean_on_property_keys() {
        let types = Arc::new(CRUDRepository::<Row>::memory(vec![]));
        let mut parents = CRUDRepository::<Row>::memory(vec![]);
        parents.add_enriched(
            Enrichment::new(
                "TypeName",
                "Type",
                "id",
                Some("Name".into()),
                EnrichmentPropertyType::Object,
            ),
            types,
            None,
        );
        let write = DefaultWriteEnrichmentStrategy::<Row>::default();
        let id = Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap();
        let mut item = Row::new();
        item.insert("Type".into(), Value::Uuid(id));
        item.insert("Active".into(), Value::Bool(true));
        let objects = <Row as crate::entity::Entity>::object_converter();
        let rows = RowTypeConverter::from({
                crate::converters::row_type_converters_from([
                    (
                        "bool",
                        "i64",
                        Box::new(FlagToLong) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
                    ),
                    (
                        "i64",
                        "bool",
                        Box::new(Flag) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
                    ),
                    (
                        "Uuid",
                        "String",
                        Box::new(UuidText) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
                    ),
                    (
                        "String",
                        "Uuid",
                        Box::new(UuidText) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
                    ),
                ])
            },
            &HashMap::from([
                ("Type".into(), "uuid".into()),
                ("Active".into(), "boolean".into()),
            ]),
        );
        let columns = write.mapped_sources(&parents.tree, &|name| {
            if name == "Type" {
                "type_id".into()
            } else {
                name.into()
            }
        });
        let converted = write
            .lookup_row(
                &parents.tree,
                &mut item,
                Schema::empty(),
                objects,
                Some(&rows),
                columns,
            )
            .await
            .unwrap();
        assert!(converted.contains_key("Type"));
        assert!(!converted.contains_key("type_id"));
        assert_eq!(converted["Type"], Value::Text(id.to_string()));
        assert_eq!(converted["Active"], Value::Int(1));
    }

    #[tokio::test]
    async fn lookup_clears_nullable_device_id_when_device_is_empty() {
        let devices = Arc::new(CRUDRepository::<Row>::memory(vec![]));
        let mut sessions = CRUDRepository::<Row>::memory(vec![]);
        sessions.add_enriched(
            Enrichment::new(
                "device",
                "device_id",
                "id",
                None,
                EnrichmentPropertyType::Object,
            ),
            devices,
            None,
        );
        let write = DefaultWriteEnrichmentStrategy::<Row>::default();
        let mut item = Row::new();
        item.insert("device_id".into(), Value::Int(9));
        let schema = Schema::new(HashMap::from([(
            "device_id".into(),
            SchemaColumn {
                nullable: true,
                ..SchemaColumn::new("integer")
            },
        )]));
        let converted = write
            .lookup_row(
                &sessions.tree,
                &mut item,
                &schema,
                <Row as crate::entity::Entity>::object_converter(),
                None,
                write.mapped_sources(&sessions.tree, &|name| name.into()),
            )
            .await
            .unwrap();
        assert_eq!(converted.get("device_id"), Some(&Value::Null));
    }
}
