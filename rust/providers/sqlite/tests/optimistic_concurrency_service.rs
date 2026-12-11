use crate::command::SqliteCommand;
use crate::connection::SqliteConnection;
use datasources::{
    eq, Casing, ChangeCasingMapper, Command, Connection, CRUDRepository, CRUDRepositoryOptions,
    CRUDWriteOptions, DatasourceError, DictionaryMapper, ICRUDRepository, Native, Row, Schema,
    SchemaColumn, Value, Where,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

fn record(pairs: &[(&str, Value)]) -> Row {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), value.clone()))
        .collect()
}

fn num(row: &Row, key: &str) -> i64 {
    match row.get(key) {
        Some(Value::Int(id)) => *id,
        _ => panic!("{key}"),
    }
}

fn text(row: &Row, key: &str) -> String {
    match row.get(key) {
        Some(Value::Text(value)) => value.clone(),
        _ => panic!("{key}"),
    }
}

fn blob(row: &Row, key: &str) -> Vec<u8> {
    match row.get(key) {
        Some(Value::Binary(value)) => value.clone(),
        _ => panic!("{key}"),
    }
}

fn integer_column(is_id: bool) -> SchemaColumn {
    SchemaColumn {
        type_name: "integer".into(),
        is_id,
        ..SchemaColumn::new("integer")
    }
}

fn mapped_crud(connection: Arc<dyn Connection>, entity: &str, table: &str, schema: Schema) -> CRUDRepository {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = entity.into();
    options.ids = vec!["Id".into()];
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([(
        entity.to_string(),
        table.to_string(),
    )])));
    options.property_mappings = Some(Arc::new(ChangeCasingMapper::new(Casing::Pascal, Casing::Snake)));
    options.schema = schema;
    CRUDRepository::<Row>::new(connection, options).unwrap()
}

fn account_schema() -> Schema {
    Schema::new(
        [
            ("Id".into(), integer_column(true)),
            ("Version".into(), integer_column(false)),
            ("Name".into(), SchemaColumn::new("string")),
        ]
        .into_iter()
        .collect(),
    )
}

fn stamp_schema() -> Schema {
    Schema::new(
        [
            ("Id".into(), integer_column(true)),
            ("Version".into(), SchemaColumn::new("binary")),
            ("Name".into(), SchemaColumn::new("string")),
        ]
        .into_iter()
        .collect(),
    )
}

struct AccountsService {
    repository: CRUDRepository,
}

impl AccountsService {
    fn new(repository: CRUDRepository) -> Self {
        Self { repository }
    }

    async fn update_by(&self, mut item: Row) -> datasources::Result<datasources::Response> {
        let expected = item.get("Version").expect("Version").clone();
        if let Value::Int(version) = expected {
            item.insert("Version".into(), Value::Int(version + 1));
        }
        let clause = Where::binary("Id", eq, item.get("Id").expect("Id").clone())
            .and("Version", eq, expected);
        let response = ICRUDRepository::update(
            &self.repository,
            item.clone(),
            Some(&clause),
            Some(&CRUDWriteOptions::require_one_row()),
        )
        .await?;
        if response.rows_affected != 1 {
            return Err(DatasourceError::message(format!(
                "Update affected {} rows",
                response.rows_affected
            )));
        }
        Ok(response)
    }

    async fn delete_by(&self, item: Row) -> datasources::Result<datasources::Response> {
        let clause = Where::binary("Id", eq, item.get("Id").expect("Id").clone()).and(
            "Version",
            eq,
            item.get("Version").expect("Version").clone(),
        );
        let response = ICRUDRepository::delete(
            &self.repository,
            item.clone(),
            Some(&clause),
            Some(&CRUDWriteOptions::require_one_row()),
        )
        .await?;
        if response.rows_affected != 1 {
            return Err(DatasourceError::message(format!(
                "Delete affected {} rows",
                response.rows_affected
            )));
        }
        Ok(response)
    }
}

struct StampsService {
    repository: CRUDRepository,
}

impl StampsService {
    fn new(repository: CRUDRepository) -> Self {
        Self { repository }
    }

    async fn update_by(&self, item: Row) -> datasources::Result<datasources::Response> {
        let expected = item.get("Version").expect("Version").clone();
        let clause = Where::binary("Id", eq, item.get("Id").expect("Id").clone())
            .and("Version", eq, expected);
        let response = ICRUDRepository::update(
            &self.repository,
            item.clone(),
            Some(&clause),
            Some(&CRUDWriteOptions::require_one_row()),
        )
        .await?;
        if response.rows_affected != 1 {
            return Err(DatasourceError::message(format!(
                "Update affected {} rows",
                response.rows_affected
            )));
        }
        Ok(response)
    }
}

async fn execute(connection: &Arc<SqliteConnection>, sql: &str) {
    SqliteCommand::new(Arc::clone(connection))
        .execute_native(&Native::new(sql), None)
        .await
        .unwrap();
}

async fn open_account() -> (CRUDRepository, AccountsService) {
    let connection = Arc::new(SqliteConnection::new(Some(":memory:".into())));
    connection.open().await.unwrap();
    execute(
        &connection,
        "
            CREATE TABLE account (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                version INTEGER NOT NULL,
                name TEXT NOT NULL
            )
        ",
    )
    .await;
    let boxed: Arc<dyn Connection> = connection;
    let repo = mapped_crud(Arc::clone(&boxed), "Account", "account", account_schema());
    let service = AccountsService::new(mapped_crud(boxed, "Account", "account", account_schema()));
    (repo, service)
}

#[tokio::test]
async fn successful_update_increments_version() {
    let (repo, service) = open_account().await;
    let mut created = repo
        .create(record(&[("Name", Value::from("alice")), ("Version", Value::Int(1))]))
        .await
        .unwrap();
    created.insert("Name".into(), Value::from("alice-v2"));
    let updated = service.update_by(created.clone()).await.unwrap();
    let loaded = repo
        .read_single_by_id(created.get("Id").unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated.rows_affected, 1);
    assert_eq!(num(&loaded, "Version"), 2);
    assert_eq!(text(&loaded, "Name"), "alice-v2");
}

#[tokio::test]
async fn stale_update_throws_and_row_is_unchanged() {
    let (repo, service) = open_account().await;
    let mut created = repo
        .create(record(&[("Name", Value::from("alice")), ("Version", Value::Int(1))]))
        .await
        .unwrap();
    created.insert("Name".into(), Value::from("alice-v2"));
    service.update_by(created.clone()).await.unwrap();
    created.insert("Name".into(), Value::from("alice-stale"));
    created.insert("Version".into(), Value::Int(1));
    let error = service.update_by(created.clone()).await.unwrap_err();
    let loaded = repo
        .read_single_by_id(created.get("Id").unwrap())
        .await
        .unwrap()
        .unwrap();
    assert!(error.to_string().contains("Update affected 0 rows"));
    assert_eq!(num(&loaded, "Version"), 2);
    assert_eq!(text(&loaded, "Name"), "alice-v2");
}

#[tokio::test]
async fn retry_with_current_version_succeeds() {
    let (repo, service) = open_account().await;
    let mut created = repo
        .create(record(&[("Name", Value::from("alice")), ("Version", Value::Int(1))]))
        .await
        .unwrap();
    created.insert("Name".into(), Value::from("alice-v2"));
    service.update_by(created.clone()).await.unwrap();
    let mut current = repo
        .read_single_by_id(created.get("Id").unwrap())
        .await
        .unwrap()
        .unwrap();
    current.insert("Name".into(), Value::from("alice-v3"));
    let updated = service.update_by(current).await.unwrap();
    let loaded = repo
        .read_single_by_id(created.get("Id").unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated.rows_affected, 1);
    assert_eq!(num(&loaded, "Version"), 3);
    assert_eq!(text(&loaded, "Name"), "alice-v3");
}

#[tokio::test]
async fn stale_delete_throws_then_current_delete_succeeds() {
    let (repo, service) = open_account().await;
    let mut created = repo
        .create(record(&[("Name", Value::from("bob")), ("Version", Value::Int(1))]))
        .await
        .unwrap();
    created.insert("Name".into(), Value::from("bob-v2"));
    service.update_by(created.clone()).await.unwrap();
    created.insert("Version".into(), Value::Int(1));
    let error = service.delete_by(created.clone()).await.unwrap_err();
    let kept = repo
        .read_single_by_id(created.get("Id").unwrap())
        .await
        .unwrap()
        .unwrap();
    assert!(error.to_string().contains("Delete affected 0 rows"));
    assert_eq!(num(&kept, "Version"), 2);
    let current = repo
        .read_single_by_id(created.get("Id").unwrap())
        .await
        .unwrap()
        .unwrap();
    let removed = service.delete_by(current).await.unwrap();
    assert_eq!(removed.rows_affected, 1);
    assert!(repo
        .read_single_by_id(created.get("Id").unwrap())
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn second_connection_with_old_version_throws() {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let uri = format!(
        "file:occ-{}?mode=memory&cache=shared",
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let writer_conn = Arc::new(SqliteConnection::new(Some(uri.clone())));
    writer_conn.open().await.unwrap();
    execute(
        &writer_conn,
        "
            CREATE TABLE account (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                version INTEGER NOT NULL,
                name TEXT NOT NULL
            )
        ",
    )
    .await;
    let reader_conn = Arc::new(SqliteConnection::new(Some(uri)));
    reader_conn.open().await.unwrap();
    let writer: Arc<dyn Connection> = writer_conn;
    let reader: Arc<dyn Connection> = reader_conn;
    let writer_repo = mapped_crud(Arc::clone(&writer), "Account", "account", account_schema());
    let reader_repo = mapped_crud(Arc::clone(&reader), "Account", "account", account_schema());
    let writer_service = AccountsService::new(mapped_crud(
        Arc::clone(&writer),
        "Account",
        "account",
        account_schema(),
    ));
    let reader_service = AccountsService::new(mapped_crud(
        Arc::clone(&reader),
        "Account",
        "account",
        account_schema(),
    ));
    let mut created = writer_repo
        .create(record(&[("Name", Value::from("carol")), ("Version", Value::Int(1))]))
        .await
        .unwrap();
    let mut stale = reader_repo
        .read_single_by_id(created.get("Id").unwrap())
        .await
        .unwrap()
        .unwrap();
    created.insert("Name".into(), Value::from("carol-writer"));
    writer_service.update_by(created.clone()).await.unwrap();
    stale.insert("Name".into(), Value::from("carol-reader"));
    let error = reader_service.update_by(stale).await.unwrap_err();
    let loaded = writer_repo
        .read_single_by_id(created.get("Id").unwrap())
        .await
        .unwrap()
        .unwrap();
    assert!(error.to_string().contains("Update affected 0 rows"));
    assert_eq!(text(&loaded, "Name"), "carol-writer");
    assert_eq!(num(&loaded, "Version"), 2);
}

#[tokio::test]
async fn missing_id_throws() {
    let (_, service) = open_account().await;
    let error = service
        .update_by(record(&[
            ("Id", Value::Int(999)),
            ("Name", Value::from("missing")),
            ("Version", Value::Int(1)),
        ]))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("Update affected 0 rows"));
    let deleted = service
        .delete_by(record(&[("Id", Value::Int(999)), ("Version", Value::Int(1))]))
        .await
        .unwrap_err();
    assert!(deleted.to_string().contains("Delete affected 0 rows"));
}

#[tokio::test]
async fn binary_stamp_does_not_increment_and_stale_throws() {
    let connection = Arc::new(SqliteConnection::new(Some(":memory:".into())));
    connection.open().await.unwrap();
    execute(
        &connection,
        "
            CREATE TABLE stamp (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                version BLOB NOT NULL,
                name TEXT NOT NULL
            )
        ",
    )
    .await;
    let boxed: Arc<dyn Connection> = connection;
    let repo = mapped_crud(Arc::clone(&boxed), "Stamp", "stamp", stamp_schema());
    let service = StampsService::new(mapped_crud(boxed, "Stamp", "stamp", stamp_schema()));
    let first = Value::Binary(vec![1]);
    let mut created = repo
        .create(record(&[("Name", Value::from("seal")), ("Version", first.clone())]))
        .await
        .unwrap();
    created.insert("Name".into(), Value::from("seal-v2"));
    let updated = service.update_by(created.clone()).await.unwrap();
    let loaded = repo
        .read_single_by_id(created.get("Id").unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated.rows_affected, 1);
    assert_eq!(blob(&loaded, "Version"), vec![1]);
    assert_eq!(text(&loaded, "Name"), "seal-v2");
    created.insert("Version".into(), Value::Binary(vec![9]));
    let error = service.update_by(created.clone()).await.unwrap_err();
    assert!(error.to_string().contains("Update affected 0 rows"));
    assert_eq!(
        text(
            &repo
                .read_single_by_id(created.get("Id").unwrap())
                .await
                .unwrap()
                .unwrap(),
            "Name"
        ),
        "seal-v2"
    );
}

#[tokio::test]
async fn repository_update_without_where_still_writes() {
    let (repo, _) = open_account().await;
    let mut created = repo
        .create(record(&[("Name", Value::from("ada")), ("Version", Value::Int(1))]))
        .await
        .unwrap();
    created.insert("Name".into(), Value::from("ada-direct"));
    created.insert("Version".into(), Value::Int(9));
    let updated = repo.update(created.clone(), None).await.unwrap();
    let loaded = repo
        .read_single_by_id(created.get("Id").unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated.rows_affected, 1);
    assert_eq!(num(&loaded, "Version"), 9);
    assert_eq!(text(&loaded, "Name"), "ada-direct");
}
