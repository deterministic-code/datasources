use datasources::{Connection, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, Entity, EnrichmentVia, ExpressionEvaluator, IReadonlyRepository, IRepository, IWhere, Row, Statement, Stream, Value, Where, async_trait, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::PhoneType;
use super::super::schemas::phone_type_schema;
use std::sync::Arc;

pub struct PhoneTypesRepository {
    pub(crate) inner: Arc<ReadonlyRepository<PhoneType>>,
}

impl PhoneTypesRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<ReadonlyRepositoryMappingOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "PhoneType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("PhoneType".into(), "phone_types".into()),
        ])));
        options.schema = phone_type_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "PhoneType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("PhoneType".into(), "phone_types".into()),
        ])));
        options.schema = phone_type_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .add_for("mysql", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "PhoneType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("PhoneType".into(), "phone_types".into()),
        ])));
        options.schema = phone_type_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .add_for("postgres", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "PhoneType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("PhoneType".into(), "phone_types".into()),
        ])));
        options.schema = phone_type_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .for_connection(connection.as_ref())?
    .read;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = ReadonlyRepository::<PhoneType>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    fn matching(clause: Option<&dyn IWhere>) -> Result<Vec<PhoneType>> {
        let items = vec![
            PhoneType { id: 1, uuid: datasources::uuid::Uuid::parse_str("775f24d4-e8cb-505c-9671-1d53c44f2780").unwrap(), name: String::from("Mobile"), ..Default::default() },
        ];
        let Some(clause) = clause else {
            return Ok(items);
        };
        let mut kept = Vec::new();
        for item in items {
            let row = <PhoneType as Entity>::object_converter().reverse_convert(&item)?;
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
        items: Result<Vec<PhoneType>>,
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<PhoneType>> + Send>> {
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
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<PhoneType>> + Send + 'a>> {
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
    ) -> Result<Option<PhoneType>> {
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
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<PhoneType>> + Send + 'a>> {
        let _ = (self, options);
        Self::into_read(Self::matching(Some(clause)))
    }

    pub async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<PhoneType>> {
        let _ = (self, options);
        Ok(Self::matching(Some(clause))?.into_iter().next())
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<Self> {
        Self::new(connection)
    }
}

impl Clone for PhoneTypesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl std::ops::Deref for PhoneTypesRepository {
    type Target = ReadonlyRepository<PhoneType>;
    fn deref(&self) -> &Self::Target {
        self.inner.as_ref()
    }
}

impl EnrichmentVia<PhoneType> for &PhoneTypesRepository {
    fn into_repos(
        self,
    ) -> (
        Arc<dyn IReadonlyRepository<PhoneType>>,
        Option<Arc<dyn ICRUDRepository<PhoneType>>>,
    ) {
        (
            Arc::new(self.clone()) as Arc<dyn IReadonlyRepository<PhoneType>>,
            None,
        )
    }
}

impl IRepository for PhoneTypesRepository {
    fn entity_type(&self) -> std::any::TypeId {
        IRepository::entity_type(self.inner.as_ref())
    }

    fn schema(&self) -> &datasources::Schema {
        IRepository::schema(self.inner.as_ref())
    }
}

#[async_trait]
impl IReadonlyRepository<PhoneType> for PhoneTypesRepository {
    fn to_crud(self: Arc<Self>) -> Option<Arc<dyn ICRUDRepository<PhoneType>>> {
        None
    }

    async fn read_single(
        &self,
        query: Option<&dyn Statement>,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<PhoneType>> {
        PhoneTypesRepository::read_single(self, query, options).await
    }

    fn read<'a>(
        &'a self,
        query: Option<&'a dyn Statement>,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<PhoneType>> + Send + 'a>> {
        PhoneTypesRepository::read(self, query, options)
    }

    async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<PhoneType>> {
        PhoneTypesRepository::read_single_where(self, clause, options).await
    }

    fn read_where<'a>(
        &'a self,
        clause: &'a dyn IWhere,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<PhoneType>> + Send + 'a>> {
        PhoneTypesRepository::read_where(self, clause, options)
    }

    fn converted_properties(&self) -> Vec<String> {
        IReadonlyRepository::converted_properties(self.inner.as_ref())
    }

    async fn read_rows_where(&self, clause: &dyn IWhere) -> Result<Vec<Row>> {
        Self::matching(Some(clause))?
            .iter()
            .map(|item| <PhoneType as Entity>::object_converter().reverse_convert(item))
            .collect()
    }

    async fn read_all_rows(&self) -> Result<Vec<Row>> {
        Self::matching(None)?
            .iter()
            .map(|item| <PhoneType as Entity>::object_converter().reverse_convert(item))
            .collect()
    }
}

datasources::bind_generated!(readonly PhoneTypesRepository, PhoneType, "PhoneType");
pub fn phone_types_row_repository(connection: Arc<dyn Connection>) -> Result<PhoneTypesRepository> {
    PhoneTypesRepository::new(connection)
}
