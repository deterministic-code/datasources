use async_trait::async_trait;
use datasources::*;
use std::any::TypeId;
use std::ops::Deref;
use std::pin::Pin;
use std::sync::Arc;

use crate::command::SqliteCommand;
use crate::connection::SqliteConnection;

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

#[tokio::test]
async fn two_argument_update_and_delete_with_icrudrepository_in_scope() {
    let connection = Arc::new(SqliteConnection::new(Some(":memory:".into())));
    connection.open().await.unwrap();
    SqliteCommand::new(Arc::clone(&connection))
        .execute_native(
            &Native::new(
                "CREATE TABLE item (id INTEGER PRIMARY KEY AUTOINCREMENT, label TEXT NOT NULL)",
            ),
            None,
        )
        .await
        .unwrap();
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Item".into();
    options.entity_mapper = Some(Arc::new(ChangeCasingMapper::new(Casing::Pascal, Casing::Snake)));
    options.property_mappings = Some(Arc::new(ChangeCasingMapper::new(Casing::Pascal, Casing::Snake)));
    options.ids = vec!["Id".into()];
    let repo = GeneratedRepo {
        inner: CRUDRepository::<Row>::new(connection, options).unwrap(),
    };
    let mut created = Row::new();
    created.insert("Label".into(), Value::from("a"));
    let created = repo.create(created).await.unwrap();
    let mut renamed = created.clone();
    renamed.insert("Label".into(), Value::from("b"));
    let updated = repo.update(renamed, None).await.unwrap();
    assert_eq!(updated.rows_affected, 1);
    let removed = repo.delete(created, None).await.unwrap();
    assert_eq!(removed.rows_affected, 1);
}
