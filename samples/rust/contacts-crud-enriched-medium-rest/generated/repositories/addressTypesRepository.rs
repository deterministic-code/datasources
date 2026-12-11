use datasources::{Connection, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, EnrichmentVia, ICRUDRepository, IReadonlyRepository, IRepository, IWhere, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Statement, Result, async_trait, Stream, Entity, ExpressionEvaluator, Value};
use super::super::AddressType;
use std::any::TypeId;
use std::collections::HashMap;
use std::ops::Deref;
use std::pin::Pin;
use std::sync::Arc;

pub struct AddressTypesRepository {
    pub(crate) inner: Arc<ReadonlyRepository<AddressType>>,
}

impl AddressTypesRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<ReadonlyRepositoryMappingOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "AddressType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("AddressType".into(), "address_types".into()),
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
        options.entity = "AddressType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("AddressType".into(), "address_types".into()),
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
        options.entity = "AddressType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("AddressType".into(), "address_types".into()),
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
        options.entity = "AddressType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("AddressType".into(), "address_types".into()),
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
        let repo = ReadonlyRepository::<AddressType>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    fn cached() -> Vec<AddressType> {
        vec![
            AddressType { id: 1, uuid: datasources::uuid::Uuid::parse_str("1e75343a-f291-5115-a555-47c1f64a2c69").unwrap(), name: String::from("Home"), ..Default::default() },
            AddressType { id: 2, uuid: datasources::uuid::Uuid::parse_str("17222ad6-7a4a-547c-b7c7-083cf9664323").unwrap(), name: String::from("Work"), ..Default::default() },
        ]
    }

    fn cache_matches_where(clause: &dyn IWhere, item: &AddressType) -> bool {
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
        let evaluator = ExpressionEvaluator;
        matches!(evaluator.evaluate_where(clause, &row), Value::Bool(true))
    }

    fn cache_read(items: Vec<AddressType>) -> Pin<Box<dyn Stream<Item = Result<AddressType>> + Send>> {
        Box::pin(CacheRead {
            items: items.into_iter(),
        })
    }

    fn cache_items(query: Option<&dyn Statement>) -> Vec<AddressType> {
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
    ) -> Pin<Box<dyn Stream<Item = Result<AddressType>> + Send + 'a>> {
        IReadonlyRepository::read(self, query, options)
    }

    pub async fn read_single(
        &self,
        query: Option<&dyn Statement>,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<AddressType>> {
        IReadonlyRepository::read_single(self, query, options).await
    }

    pub fn read_where<'a>(
        &'a self,
        clause: &'a dyn IWhere,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<AddressType>> + Send + 'a>> {
        IReadonlyRepository::read_where(self, clause, options)
    }

    pub async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<AddressType>> {
        IReadonlyRepository::read_single_where(self, clause, options).await
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<AddressType>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "AddressType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("AddressType".into(), "address_types".into()),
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
        let repo = ReadonlyRepository::<AddressType>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for AddressTypesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl Deref for AddressTypesRepository {
    type Target = ReadonlyRepository<AddressType>;
    fn deref(&self) -> &Self::Target {
        self.inner.as_ref()
    }
}

impl EnrichmentVia<AddressType> for &AddressTypesRepository {
    fn into_repos(
        self,
    ) -> (
        Arc<dyn IReadonlyRepository<AddressType>>,
        Option<Arc<dyn ICRUDRepository<AddressType>>>,
    ) {
        (
            Arc::new(self.clone()) as Arc<dyn IReadonlyRepository<AddressType>>,
            None,
        )
    }
}

impl IRepository for AddressTypesRepository {
    fn entity_type(&self) -> TypeId {
        IRepository::entity_type(self.inner.as_ref())
    }

    fn schema(&self) -> &Schema {
        self.inner.schema()
    }
}

#[async_trait]
impl IReadonlyRepository<AddressType> for AddressTypesRepository {
    fn to_crud(self: Arc<Self>) -> Option<Arc<dyn ICRUDRepository<AddressType>>> {
        None
    }

    async fn read_single(
        &self,
        query: Option<&dyn Statement>,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<AddressType>> {
        let _ = options;
        Ok(Self::cache_items(query).into_iter().next())
    }

    fn read<'a>(
        &'a self,
        query: Option<&'a dyn Statement>,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<AddressType>> + Send + 'a>> {
        let _ = options;
        Self::cache_read(Self::cache_items(query))
    }

    async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<AddressType>> {
        let _ = options;
        Ok(Self::cached().into_iter().find(|item| Self::cache_matches_where(clause, item)))
    }

    fn read_where<'a>(
        &'a self,
        clause: &'a dyn IWhere,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<AddressType>> + Send + 'a>> {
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


pub fn address_types_row_repository(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<datasources::Row>> {
        let options = AddressTypesRepository::options(Arc::clone(&connection))?;
    ReadonlyRepository::<datasources::Row>::new(connection, options)
}
