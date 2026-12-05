use crate::api::Api;
use crate::clock::Clock;
use crate::repos;
use datasources::Driver;
use std::collections::HashMap;

#[tokio::test]
async fn maps_datasource_errors() {
    let mut options = HashMap::new();
    options.insert("DATASOURCE_URL".into(), "sqlite:///:memory:".into());
    let connection = datasources_sqlite::SqliteDriver.connection(Some(&options));
    connection.open().await.unwrap();
    let (contacts, legacy, groups_repo) = repos::open(connection, None).unwrap();
    let api = Api::new(contacts, legacy, groups_repo, Clock::new());
    assert_eq!(api.handle("GET", "/contacts", None).await.unwrap().status, 400);
}

#[tokio::test]
async fn clock_defaults_cover_now() {
    let _ = Clock::new().now();
    let _ = Clock::default().uuid();
}

#[tokio::test]
async fn round_trips_legacy_contact_service() {
    use crate::repositories::legacy_contacts_repository::LegacyContactsRepository;
    use crate::services::legacyContactsService::LegacyContactsService;
    use crate::LegacyContact;
    use datasources::{ICRUDRepository, Native};
    use std::sync::Arc;

    let mut options = HashMap::new();
    options.insert("DATASOURCE_URL".into(), "sqlite:///:memory:".into());
    let connection = datasources_sqlite::SqliteDriver.connection(Some(&options));
    connection.open().await.unwrap();
    connection
        .create_command()
        .execute_native(
            &Native::new(
                "CREATE TABLE OldContactsTbl (
                CntID TEXT PRIMARY KEY,
                FirstNm TEXT NOT NULL,
                LastNm TEXT NOT NULL,
                EmailAddr TEXT,
                ImpDate TEXT
            )",
            ),
            None,
        )
        .await
        .unwrap();
    let repo = LegacyContactsRepository::new(connection).unwrap();
    let created = repo
        .create(LegacyContact {
            key: "ada".into(),
            first_name: "Ada".into(),
            last_name: "Lovelace".into(),
            email: Some("ada@example.com".into()),
            imported_at: None,
        })
        .await
        .unwrap();
    let service = LegacyContactsService::new(Arc::new(repo));
    let found = service.get_by_email("ada@example.com".into()).await.unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].key, created.key);
    assert_eq!(
        service
            .get_by_first_name_and_last_name("Ada".into(), "Lovelace".into())
            .await
            .unwrap()[0]
            .key,
        created.key
    );

    let updated = service
        .update_set_first_name_by_email("Augusta".into(), "ada@example.com".into())
        .await
        .unwrap();
    assert_eq!(updated.rows_affected, 1);
    assert_eq!(
        service.get_by_email("ada@example.com".into()).await.unwrap()[0].first_name,
        "Augusta"
    );

    let deleted = service.delete_by_email("ada@example.com".into()).await.unwrap();
    assert_eq!(deleted.rows_affected, 1);
    assert!(service.get_by_email("ada@example.com".into()).await.unwrap().is_empty());
}
