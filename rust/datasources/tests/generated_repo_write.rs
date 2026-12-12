use async_trait::async_trait;
use datasources::*;
use datasources_memory::MemoryDriver;
use std::any::TypeId;
use std::ops::Deref;
use std::pin::Pin;
use std::sync::Arc;

struct GeneratedRepo {
    inner: CRUDRepository,
}

impl Deref for GeneratedRepo {
    type Target = CRUDRepository;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl GeneratedRepo {
    pub async fn update(&self, item: Row, by_where: Option<&dyn IWhere>) -> Result<Response> {
        ICRUDRepository::update(self, item, by_where, None).await
    }

    pub async fn delete(&self, item: Row, by_where: Option<&dyn IWhere>) -> Result<Response> {
        ICRUDRepository::delete(self, item, by_where, None).await
    }
}

impl IRepository for GeneratedRepo {
    fn entity_type(&self) -> TypeId {
        self.inner.entity_type()
    }

    fn schema(&self) -> &Schema {
        self.inner.schema()
    }
}

#[async_trait]
impl IReadonlyRepository for GeneratedRepo {
    fn to_crud(self: Arc<Self>) -> Option<Arc<dyn ICRUDRepository>> {
        Some(self)
    }

    async fn read_single(
        &self,
        query: Option<&dyn Statement>,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<Row>> {
        self.inner.read_single(query, options).await
    }

    fn read<'a>(
        &'a self,
        query: Option<&'a dyn Statement>,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<Row>> + Send + 'a>> {
        IReadonlyRepository::read(&self.inner, query, options)
    }

    async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<Row>> {
        self.inner.read_single_where(clause, options).await
    }

    fn read_where<'a>(
        &'a self,
        clause: &'a dyn IWhere,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<Row>> + Send + 'a>> {
        IReadonlyRepository::read_where(&self.inner, clause, options)
    }
}

#[async_trait]
impl ICRUDRepository for GeneratedRepo {
    async fn create(&self, item: Row) -> Result<Row> {
        self.inner.create(item).await
    }

    async fn update(
        &self,
        item: Row,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response> {
        ICRUDRepository::update(&self.inner, item, by_where, options).await
    }

    async fn delete(
        &self,
        item: Row,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response> {
        ICRUDRepository::delete(&self.inner, item, by_where, options).await
    }

    async fn read_single_by_id(&self, id: &dyn IdKey) -> Result<Option<Row>> {
        self.inner.read_single_by_id(id).await
    }

    async fn create_row(&self, item: Row) -> Result<Row> {
        ICRUDRepository::create_row(&self.inner, item).await
    }

    async fn update_row(
        &self,
        item: Row,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response> {
        ICRUDRepository::update_row(&self.inner, item, by_where, options).await
    }

    async fn delete_row(
        &self,
        item: Row,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response> {
        ICRUDRepository::delete_row(&self.inner, item, by_where, options).await
    }
}

fn record(pairs: &[(&str, Value)]) -> Row {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), value.clone()))
        .collect()
}

async fn open() -> GeneratedRepo {
    let connection = MemoryDriver.connection(None);
    connection.open().await.unwrap();
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "item".into();
    options.ids = vec!["id".into()];
    GeneratedRepo {
        inner: CRUDRepository::<Row>::new(connection, options).unwrap(),
    }
}

#[tokio::test]
async fn two_argument_update_and_delete_with_icrudrepository_in_scope() {
    let repo = open().await;
    repo.create(record(&[("id", Value::Int(1)), ("label", Value::from("a"))]))
        .await
        .unwrap();
    let updated = repo
        .update(record(&[("id", Value::Int(1)), ("label", Value::from("b"))]), None)
        .await
        .unwrap();
    assert_eq!(updated.rows_affected, 1);
    let removed = repo
        .delete(record(&[("id", Value::Int(1))]), None)
        .await
        .unwrap();
    assert_eq!(removed.rows_affected, 1);
    let dyn_repo: Arc<dyn ICRUDRepository> = Arc::new(open().await);
    dyn_repo
        .create(record(&[("id", Value::Int(2)), ("label", Value::from("c"))]))
        .await
        .unwrap();
    let removed = dyn_repo
        .delete(record(&[("id", Value::Int(2))]), None, None)
        .await
        .unwrap();
    assert_eq!(removed.rows_affected, 1);
}
