use datasources::{Connection, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, Entity, EnrichmentVia, ExpressionEvaluator, IReadonlyRepository, IRepository, IWhere, Row, Statement, Stream, Value, Where, async_trait, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::ContactSource;
use super::super::schemas::contact_source_schema;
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
        options.schema = contact_source_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactSource".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSource".into(), "contact_sources".into()),
        ])));
        options.schema = contact_source_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .add_for("mysql", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactSource".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSource".into(), "contact_sources".into()),
        ])));
        options.schema = contact_source_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        options
    })
    .add_for("postgres", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactSource".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSource".into(), "contact_sources".into()),
        ])));
        options.schema = contact_source_schema();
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

    fn matching(clause: Option<&dyn IWhere>) -> Result<Vec<ContactSource>> {
        let items = vec![
            ContactSource { id: 1, uuid: datasources::uuid::Uuid::parse_str("1d3e841c-6a99-5e61-8283-879f22e8d932").unwrap(), name: String::from("Manual"), ..Default::default() },
            ContactSource { id: 2, uuid: datasources::uuid::Uuid::parse_str("38dd404e-9605-5681-a425-678204a8ae48").unwrap(), name: String::from("Imported"), description: Some(String::from("Loaded from a CSV or vCard import.")), ..Default::default() },
            ContactSource { id: 3, uuid: datasources::uuid::Uuid::parse_str("ef86312e-ba98-502a-90c7-96af9357a65b").unwrap(), name: String::from("OAuth"), description: Some(String::from("Synced from a third-party provider.")), ..Default::default() },
        ];
        let Some(clause) = clause else {
            return Ok(items);
        };
        let mut kept = Vec::new();
        for item in items {
            let row = <ContactSource as Entity>::object_converter().reverse_convert(&item)?;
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
        items: Result<Vec<ContactSource>>,
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<ContactSource>> + Send>> {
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
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<ContactSource>> + Send + 'a>> {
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
    ) -> Result<Option<ContactSource>> {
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
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<ContactSource>> + Send + 'a>> {
        let _ = (self, options);
        Self::into_read(Self::matching(Some(clause)))
    }

    pub async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<ContactSource>> {
        let _ = (self, options);
        Ok(Self::matching(Some(clause))?.into_iter().next())
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<Self> {
        Self::new(connection)
    }
}

impl Clone for ContactSourcesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl std::ops::Deref for ContactSourcesRepository {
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
    fn entity_type(&self) -> std::any::TypeId {
        IRepository::entity_type(self.inner.as_ref())
    }

    fn schema(&self) -> &datasources::Schema {
        IRepository::schema(self.inner.as_ref())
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
        ContactSourcesRepository::read_single(self, query, options).await
    }

    fn read<'a>(
        &'a self,
        query: Option<&'a dyn Statement>,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<ContactSource>> + Send + 'a>> {
        ContactSourcesRepository::read(self, query, options)
    }

    async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<ContactSource>> {
        ContactSourcesRepository::read_single_where(self, clause, options).await
    }

    fn read_where<'a>(
        &'a self,
        clause: &'a dyn IWhere,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> std::pin::Pin<Box<dyn Stream<Item = Result<ContactSource>> + Send + 'a>> {
        ContactSourcesRepository::read_where(self, clause, options)
    }

    fn converted_properties(&self) -> Vec<String> {
        IReadonlyRepository::converted_properties(self.inner.as_ref())
    }

    async fn read_rows_where(&self, clause: &dyn IWhere) -> Result<Vec<Row>> {
        Self::matching(Some(clause))?
            .iter()
            .map(|item| <ContactSource as Entity>::object_converter().reverse_convert(item))
            .collect()
    }

    async fn read_all_rows(&self) -> Result<Vec<Row>> {
        Self::matching(None)?
            .iter()
            .map(|item| <ContactSource as Entity>::object_converter().reverse_convert(item))
            .collect()
    }
}

datasources::bind_generated!(readonly ContactSourcesRepository, ContactSource, "ContactSource");
pub fn contact_sources_row_repository(connection: Arc<dyn Connection>) -> Result<ContactSourcesRepository> {
    ContactSourcesRepository::new(connection)
}
