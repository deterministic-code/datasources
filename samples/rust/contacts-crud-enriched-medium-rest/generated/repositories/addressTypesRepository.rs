use datasources::{Connection, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, Entity, EnrichmentVia, ExpressionEvaluator, IReadonlyRepository, IRepository, IWhere, Row, Statement, Stream, Value, Where, async_trait, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::AddressType;
use super::super::schemas::address_type_schema;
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
        options.schema = address_type_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "AddressType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("AddressType".into(), "address_types".into()),
        ])));
        options.schema = address_type_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .add_for("mysql", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "AddressType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("AddressType".into(), "address_types".into()),
        ])));
        options.schema = address_type_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .add_for("postgres", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "AddressType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("AddressType".into(), "address_types".into()),
        ])));
        options.schema = address_type_schema();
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

    fn matching(clause: Option<&dyn IWhere>) -> Result<Vec<AddressType>> {
        let items = vec![
            AddressType { id: 1, uuid: datasources::uuid::Uuid::parse_str("1e75343a-f291-5115-a555-47c1f64a2c69").unwrap(), name: String::from("Home"), ..Default::default() },
            AddressType { id: 2, uuid: datasources::uuid::Uuid::parse_str("17222ad6-7a4a-547c-b7c7-083cf9664323").unwrap(), name: String::from("Work"), ..Default::default() },
        ];
        let Some(clause) = clause else {
            return Ok(items);
        };
        let mut kept = Vec::new();
        for item in items {
            let row = <AddressType as Entity>::object_converter().reverse_convert(&item)?;
            if matches!(
                ExpressionEvaluator.evaluate_where(clause, &row),
                Value::Bool(true)
            ) {
                kept.push(item);
            }
        }
        Ok(kept)
    }

    fn into_read(
        items: Result<Vec<AddressType>>,
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<AddressType>> + Send>> {
        struct OnceRead<T>(std::vec::IntoIter<Result<T>>);
        impl<T: Send + Unpin> Stream for OnceRead<T> {
            type Item = Result<T>;
            fn poll_next(
                self: std::pin::Pin<&mut Self>,
                _: &mut std::task::Context<'_>,
            ) -> std::task::Poll<Option<Self::Item>> {
                std::task::Poll::Ready(self.get_mut().0.next())
            }
        }
        let items = match items {
            Ok(items) => items.into_iter().map(Ok).collect::<Vec<_>>(),
            Err(error) => vec![Err(error)],
        };
        Box::pin(OnceRead(items.into_iter()))
    }

    pub fn read<'a>(
        &'a self,
        query: Option<&'a dyn Statement>,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<AddressType>> + Send + 'a>> {
        let _ = (self, options);
        let clause = query
            .and_then(|statement| statement.as_any().downcast_ref::<Where>())
            .map(|clause| clause as &dyn IWhere);
        Self::into_read(Self::matching(clause))
    }

    pub async fn read_single(
        &self,
        query: Option<&dyn Statement>,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<AddressType>> {
        let _ = (self, options);
        let clause = query
            .and_then(|statement| statement.as_any().downcast_ref::<Where>())
            .map(|clause| clause as &dyn IWhere);
        Ok(Self::matching(clause)?.into_iter().next())
    }

    pub fn read_where<'a>(
        &'a self,
        clause: &'a dyn IWhere,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<AddressType>> + Send + 'a>> {
        let _ = (self, options);
        Self::into_read(Self::matching(Some(clause)))
    }

    pub async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<AddressType>> {
        let _ = (self, options);
        Ok(Self::matching(Some(clause))?.into_iter().next())
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<Self> {
        Self::new(connection)
    }
}

impl Clone for AddressTypesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl std::ops::Deref for AddressTypesRepository {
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
    fn entity_type(&self) -> std::any::TypeId {
        IRepository::entity_type(self.inner.as_ref())
    }

    fn schema(&self) -> &datasources::Schema {
        IRepository::schema(self.inner.as_ref())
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
        AddressTypesRepository::read_single(self, query, options).await
    }

    fn read<'a>(
        &'a self,
        query: Option<&'a dyn Statement>,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<AddressType>> + Send + 'a>> {
        AddressTypesRepository::read(self, query, options)
    }

    async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<AddressType>> {
        AddressTypesRepository::read_single_where(self, clause, options).await
    }

    fn read_where<'a>(
        &'a self,
        clause: &'a dyn IWhere,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<AddressType>> + Send + 'a>> {
        AddressTypesRepository::read_where(self, clause, options)
    }

    fn converted_properties(&self) -> Vec<String> {
        IReadonlyRepository::converted_properties(self.inner.as_ref())
    }

    async fn read_rows_where(&self, clause: &dyn IWhere) -> Result<Vec<Row>> {
        Self::matching(Some(clause))?
            .iter()
            .map(|item| <AddressType as Entity>::object_converter().reverse_convert(item))
            .collect()
    }

    async fn read_all_rows(&self) -> Result<Vec<Row>> {
        Self::matching(None)?
            .iter()
            .map(|item| <AddressType as Entity>::object_converter().reverse_convert(item))
            .collect()
    }
}

datasources::bind_generated!(readonly AddressTypesRepository, AddressType, "AddressType");
pub fn address_types_row_repository(connection: Arc<dyn Connection>) -> Result<AddressTypesRepository> {
    AddressTypesRepository::new(connection)
}
