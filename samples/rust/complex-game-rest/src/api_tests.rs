use crate::clock::Clock;
use crate::generated::repositories::rolesRepository::RolesRepository;
use crate::generated::services::rolesService::RolesService;
use crate::generated::Role;
use datasources::{Driver, ICRUDRepository, Native};
use std::collections::HashMap;
use std::sync::Arc;

#[tokio::test]
async fn clock_defaults_cover_now() {
    let _ = Clock::new().now();
    let _ = Clock::default().uuid();
}

#[tokio::test]
async fn round_trips_role_service() {
    let mut options = HashMap::new();
    options.insert("DATASOURCE_URL".into(), "sqlite:///:memory:".into());
    let connection = datasources_sqlite::SqliteDriver.connection(Some(&options));
    connection.open().await.unwrap();
    connection
        .create_command()
        .execute_native(
            &Native::new(
                "CREATE TABLE roles (
                id INTEGER PRIMARY KEY,
                uuid TEXT,
                created TEXT,
                updated TEXT NOT NULL DEFAULT '2020-01-01T00:00:00.000Z',
                version BLOB,
                name TEXT NOT NULL,
                description TEXT,
                is_enabled INTEGER NOT NULL DEFAULT 1
            )",
            ),
            None,
        )
        .await
        .unwrap();
    let repo = RolesRepository::new(connection).unwrap();
    let created = repo
        .create(Role {
            name: "admin".into(),
            description: "all".into(),
            ..Default::default()
        })
        .await
        .unwrap();
    let service = RolesService::new(Arc::new(repo));
    let found = service.get_by_name("admin".into()).await.unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, created.id);
    assert_eq!(
        service.get_name_by_id(created.id).await.unwrap(),
        vec!["admin".to_string()]
    );
    assert_eq!(
        service.get_single_by_uuid(found[0].uuid).await.unwrap().unwrap().id,
        created.id
    );
    assert!(service
        .get_by_is_enabled(true)
        .await
        .unwrap()
        .iter()
        .any(|row| row.id == created.id));
    assert!(service
        .get_by_greater_than_id(0)
        .await
        .unwrap()
        .iter()
        .any(|row| row.id == created.id));

    let mut renamed = created.clone();
    renamed.name = "owner".into();
    let updated = service.update_by(renamed).await.unwrap();
    assert_eq!(updated.rows_affected, 1);
    assert_eq!(
        service.get_by_name("owner".into()).await.unwrap()[0].id,
        created.id
    );

    let deleted = service.delete_by_name("owner".into()).await.unwrap();
    assert_eq!(deleted.rows_affected, 1);
    assert!(service.get_by_name("owner".into()).await.unwrap().is_empty());
}
