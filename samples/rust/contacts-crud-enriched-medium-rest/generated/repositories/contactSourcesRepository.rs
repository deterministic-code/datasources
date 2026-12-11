use datasources::{Connection, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, EnrichmentVia, ICRUDRepository, IReadonlyRepository, IRepository, IWhere, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Statement, Result, async_trait, Stream, Entity, ExpressionEvaluator, Value};
use super::super::ContactSource;
use std::any::TypeId;
use std::collections::HashMap;
use std::ops::Deref;
use std::pin::Pin;
use std::sync::Arc;

pub struct ContactSourcesRepository {
    pub(crate) inner: Arc<ReadonlyRepository<ContactSource>>,
}

impl ContactSourcesRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<ReadonlyRepositoryMappingOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactSource".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSource".into(), "contact_sources".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("uuid".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: true, is_id: false }),
            ("created".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
            ("updated".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
            ("version".into(), SchemaColumn { type_name: "binary".into(), nullable: false, has_default: true, is_id: false }),
            ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("description".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactSource".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSource".into(), "contact_sources".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("uuid".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: true, is_id: false }),
            ("created".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
            ("updated".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
            ("version".into(), SchemaColumn { type_name: "binary".into(), nullable: false, has_default: true, is_id: false }),
            ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("description".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .add_for("mysql", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactSource".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSource".into(), "contact_sources".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("uuid".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: true, is_id: false }),
            ("created".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
            ("updated".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
            ("version".into(), SchemaColumn { type_name: "binary".into(), nullable: false, has_default: true, is_id: false }),
            ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("description".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .add_for("postgres", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactSource".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSource".into(), "contact_sources".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("uuid".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: true, is_id: false }),
            ("created".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
            ("updated".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
            ("version".into(), SchemaColumn { type_name: "binary".into(), nullable: false, has_default: true, is_id: false }),
            ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("description".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .for_connection(connection.as_ref())?
    .read;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = ReadonlyRepository::<ContactSource>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    fn cached() -> Vec<ContactSource> {
        vec![
            ContactSource { id: 1, uuid: datasources::uuid::Uuid::parse_str("1d3e841c-6a99-5e61-8283-879f22e8d932").unwrap(), name: String::from("Manual"), ..Default::default() },
            ContactSource { id: 2, uuid: datasources::uuid::Uuid::parse_str("38dd404e-9605-5681-a425-678204a8ae48").unwrap(), name: String::from("Imported"), description: Some(String::from("Loaded from a CSV or vCard import.")), ..Default::default() },
            ContactSource { id: 3, uuid: datasources::uuid::Uuid::parse_str("ef86312e-ba98-502a-90c7-96af9357a65b").unwrap(), name: String::from("OAuth"), description: Some(String::from("Synced from a third-party provider.")), ..Default::default() },
        ]
    }

    fn cache_matches_where(clause: &dyn IWhere, item: &ContactSource) -> bool {
        let mut row = datasources::Row::new();
        if let Some(value) = Entity::cell(item, "id") {
            row.insert("id".into(), value);
        }
        if let Some(value) = Entity::cell(item, "uuid") {
            row.insert("uuid".into(), value);
        }
        if let Some(value) = Entity::cell(item, "name") {
            row.insert("name".into(), value);
        }
        if let Some(value) = Entity::cell(item, "description") {
            row.insert("description".into(), value);
        }
        let evaluator = ExpressionEvaluator;
        matches!(evaluator.evaluate_where(clause, &row), Value::Bool(true))
    }

    fn cache_read(items: Vec<ContactSource>) -> Pin<Box<dyn Stream<Item = Result<ContactSource>> + Send>> {
        Box::pin(CacheRead {
            items: items.into_iter(),
        })
    }

    fn cache_items(query: Option<&dyn Statement>) -> Vec<ContactSource> {
        match query.and_then(|q| q.predicate()) {
            Some(clause) => Self::cached()
                .into_iter()
                .filter(|item| Self::cache_matches_where(clause, item))
                .collect(),
            None => Self::cached(),
        }
    }

    pub fn read<'a>(
        &'a self,
        query: Option<&'a dyn Statement>,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<ContactSource>> + Send + 'a>> {
        IReadonlyRepository::read(self, query, options)
    }

    pub async fn read_single(
        &self,
        query: Option<&dyn Statement>,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<ContactSource>> {
        IReadonlyRepository::read_single(self, query, options).await
    }

    pub fn read_where<'a>(
        &'a self,
        clause: &'a dyn IWhere,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<ContactSource>> + Send + 'a>> {
        IReadonlyRepository::read_where(self, clause, options)
    }

    pub async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<ContactSource>> {
        IReadonlyRepository::read_single_where(self, clause, options).await
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<ContactSource>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "ContactSource".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSource".into(), "contact_sources".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("uuid".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: true, is_id: false }),
            ("created".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
            ("updated".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
            ("version".into(), SchemaColumn { type_name: "binary".into(), nullable: false, has_default: true, is_id: false }),
            ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("description".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        let repo = ReadonlyRepository::<ContactSource>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for ContactSourcesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl Deref for ContactSourcesRepository {
    type Target = ReadonlyRepository<ContactSource>;
    fn deref(&self) -> &Self::Target {
        self.inner.as_ref()
    }
}

impl EnrichmentVia<ContactSource> for &ContactSourcesRepository {
    fn into_repos(
        self,
    ) -> (
        Arc<dyn IReadonlyRepository<ContactSource>>,
        Option<Arc<dyn ICRUDRepository<ContactSource>>>,
    ) {
        (
            Arc::new(self.clone()) as Arc<dyn IReadonlyRepository<ContactSource>>,
            None,
        )
    }
}

impl IRepository for ContactSourcesRepository {
    fn entity_type(&self) -> TypeId {
        IRepository::entity_type(self.inner.as_ref())
    }

    fn schema(&self) -> &Schema {
        self.inner.schema()
    }
}

#[async_trait]
impl IReadonlyRepository<ContactSource> for ContactSourcesRepository {
    fn to_crud(self: Arc<Self>) -> Option<Arc<dyn ICRUDRepository<ContactSource>>> {
        None
    }

    async fn read_single(
        &self,
        query: Option<&dyn Statement>,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<ContactSource>> {
        let _ = options;
        Ok(Self::cache_items(query).into_iter().next())
    }

    fn read<'a>(
        &'a self,
        query: Option<&'a dyn Statement>,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<ContactSource>> + Send + 'a>> {
        let _ = options;
        Self::cache_read(Self::cache_items(query))
    }

    async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<ContactSource>> {
        let _ = options;
        Ok(Self::cached().into_iter().find(|item| Self::cache_matches_where(clause, item)))
    }

    fn read_where<'a>(
        &'a self,
        clause: &'a dyn IWhere,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<ContactSource>> + Send + 'a>> {
        let _ = options;
        Self::cache_read(
            Self::cached()
                .into_iter()
                .filter(|item| Self::cache_matches_where(clause, item))
                .collect(),
        )
    }
}

struct CacheRead<T> {
    items: std::vec::IntoIter<T>,
}

impl<T: Send + Unpin> Stream for CacheRead<T> {
    type Item = Result<T>;

    fn poll_next(self: Pin<&mut Self>, _: &mut std::task::Context<'_>) -> std::task::Poll<Option<Self::Item>> {
        std::task::Poll::Ready(self.get_mut().items.next().map(Ok))
    }
}


pub fn contact_sources_row_repository(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<datasources::Row>> {
        let options = ContactSourcesRepository::options(Arc::clone(&connection))?;
    ReadonlyRepository::<datasources::Row>::new(connection, options)
}
