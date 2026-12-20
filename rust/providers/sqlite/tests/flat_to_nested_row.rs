use crate::command::SqliteCommand;
use crate::connection::SqliteConnection;
use datasources::{
    decode_rows, Command, Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper,
    Enrichment, EnrichmentPropertyType, FlatToNestedEnrichmentStrategy, IReadonlyRepository, Native,
    Row, RowTypeConverter, Schema, SchemaColumn, Value, WhereText,
};
use futures_util::TryStreamExt;
use std::collections::HashMap;
use std::sync::Arc;

async fn seed() -> Arc<SqliteConnection> {
    let conn = Arc::new(SqliteConnection::new(Some(":memory:".into())));
    conn.open().await.unwrap();
    let command = SqliteCommand::new(Arc::clone(&conn));
    for sql in [
        "CREATE TABLE contacts (id INTEGER PRIMARY KEY, first_name TEXT)",
        "CREATE TABLE addresses (id INTEGER PRIMARY KEY, contact_id INTEGER, city TEXT)",
        "CREATE TABLE phones (id INTEGER PRIMARY KEY, contact_id INTEGER, number TEXT)",
        "CREATE TABLE contact_settings (contact_id INTEGER, key TEXT, value TEXT, PRIMARY KEY (contact_id, key))",
        "INSERT INTO contacts (id, first_name) VALUES (1, 'First1'), (2, 'First2')",
        "INSERT INTO addresses (id, contact_id, city) VALUES (1, 1, 'Town'), (2, 1, 'Other'), (3, 2, 'West'), (4, 2, 'East')",
        "INSERT INTO phones (id, contact_id, number) VALUES (1, 1, '5550000'), (2, 1, '5550001'), (3, 2, '5550002'), (4, 2, '5550003')",
        "INSERT INTO contact_settings (contact_id, key, value) VALUES (1, 'k0', 'light'), (1, 'k1', 'dark'), (2, 'k0', 'on'), (2, 'k1', 'off')",
    ] {
        command.execute_native(&Native::new(sql), None).await.unwrap();
    }
    conn
}

fn row_repo(
    connection: Arc<dyn Connection>,
    entity: &str,
    table: &str,
    properties: &[(&str, &str)],
    columns: &[&str],
    ids: &[&str],
    with_schema: bool,
) -> CRUDRepository<Row> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = entity.into();
    options.ids = ids.iter().map(|id| (*id).to_string()).collect();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([(
        entity.to_string(),
        table.to_string(),
    )])));
    options.property_mappings = Some(Arc::new(DictionaryMapper::new(
        properties
            .iter()
            .map(|(from, to)| ((*from).to_string(), (*to).to_string())),
    )));
    options.read_properties = columns.iter().map(|column| (*column).to_string()).collect();
    if with_schema {
        options.schema = Schema {
            type_name: entity.into(),
            columns: columns
                .iter()
                .map(|name| ((*name).to_string(), SchemaColumn::new("string")))
                .collect(),
        };
    }
    options.row_converter = Some(RowTypeConverter::from(HashMap::new(), &HashMap::new()));
    CRUDRepository::<Row>::new(connection, options).unwrap()
}

fn contact_repo(connection: Arc<dyn Connection>, with_schema: bool) -> CRUDRepository<Row> {
    row_repo(
        connection,
        "Contact",
        "contacts",
        &[("firstName", "first_name")],
        &["id", "firstName"],
        &["id"],
        with_schema,
    )
}

fn address_repo(connection: Arc<dyn Connection>, with_schema: bool) -> CRUDRepository<Row> {
    row_repo(
        connection,
        "Address",
        "addresses",
        &[("contactId", "contact_id")],
        &["id", "contactId", "city"],
        &["id"],
        with_schema,
    )
}

fn phone_repo(connection: Arc<dyn Connection>, with_schema: bool) -> CRUDRepository<Row> {
    row_repo(
        connection,
        "Phone",
        "phones",
        &[("contactId", "contact_id")],
        &["id", "contactId", "number"],
        &["id"],
        with_schema,
    )
}

fn settings_repo(connection: Arc<dyn Connection>, with_schema: bool) -> CRUDRepository<Row> {
    row_repo(
        connection,
        "ContactSettings",
        "contact_settings",
        &[("contactId", "contact_id")],
        &["contactId", "key", "value"],
        &["contactId", "key"],
        with_schema,
    )
}

fn join_contact(connection: Arc<dyn Connection>, with_schema: bool) -> CRUDRepository<Row> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Contact".into();
    options.ids = vec!["id".into()];
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("Contact".to_string(), "contacts".to_string()),
        ("Address".to_string(), "addresses".to_string()),
        ("Phone".to_string(), "phones".to_string()),
        ("ContactSettings".to_string(), "contact_settings".to_string()),
    ])));
    options.property_mappings = Some(Arc::new(DictionaryMapper::new([
        ("firstName".to_string(), "first_name".to_string()),
        ("contactId".to_string(), "contact_id".to_string()),
    ])));
    options.read_properties = vec!["id".into(), "firstName".into()];
    if with_schema {
        options.schema = Schema {
            type_name: "Contact".into(),
            columns: HashMap::from([
                ("id".into(), SchemaColumn::new("string")),
                ("firstName".into(), SchemaColumn::new("string")),
            ]),
        };
    }
    options.row_converter = Some(RowTypeConverter::from(HashMap::new(), &HashMap::new()));
    CRUDRepository::<Row>::new(connection, options).unwrap()
}

fn enrich(contacts: &mut CRUDRepository<Row>, connection: Arc<dyn Connection>, with_schema: bool) {
    let join = Arc::new(join_contact(Arc::clone(&connection), with_schema));
    contacts.add_enriched(
        Enrichment::new("addresses", "id", "contactId", None, EnrichmentPropertyType::List),
        Arc::new(address_repo(Arc::clone(&connection), with_schema)),
        Some(Arc::new(FlatToNestedEnrichmentStrategy::new(Arc::clone(&join) as _))),
    );
    contacts.add_enriched(
        Enrichment::new("phones", "id", "contactId", None, EnrichmentPropertyType::List),
        Arc::new(phone_repo(Arc::clone(&connection), with_schema)),
        Some(Arc::new(FlatToNestedEnrichmentStrategy::new(Arc::clone(&join) as _))),
    );
    contacts.add_enriched(
        Enrichment::new(
            "settings",
            "id",
            "contactId",
            Some("value".into()),
            EnrichmentPropertyType::Dictionary,
        )
        .with_dictionary_key("key"),
        Arc::new(settings_repo(connection, with_schema)),
        Some(Arc::new(FlatToNestedEnrichmentStrategy::new(join))),
    );
}

fn encoded_count(row: &Row, name: &str) -> usize {
    decode_rows(row.get(name)).len()
}

#[tokio::test]
async fn row_schema_flat_to_nested_fills_lists_and_dictionary() {
    let conn = seed().await;
    let mut contacts = contact_repo(Arc::clone(&conn) as _, true);
    enrich(&mut contacts, conn as _, true);
    let loaded = contacts
        .read_where(&WhereText::new("id IN (1, 2)"), None)
        .try_collect::<Vec<_>>()
        .await
        .unwrap();
    assert_eq!(loaded.len(), 2, "{loaded:?}");
    for row in &loaded {
        assert_eq!(encoded_count(row, "addresses"), 2, "{:?}", row.get("addresses"));
        assert_eq!(encoded_count(row, "phones"), 2, "{:?}", row.get("phones"));
        assert_eq!(encoded_count(row, "settings"), 2, "{:?}", row.get("settings"));
    }
    let cities: Vec<_> = decode_rows(loaded[0].get("addresses"))
        .into_iter()
        .filter_map(|address| match address.get("city") {
            Some(Value::Text(city)) => Some(city.clone()),
            _ => None,
        })
        .collect();
    assert!(cities.contains(&"Town".to_string()), "{cities:?}");
    assert!(cities.contains(&"Other".to_string()), "{cities:?}");
}

#[tokio::test]
async fn empty_row_schema_flat_to_nested_collapses_related_rows() {
    let conn = seed().await;
    let mut contacts = contact_repo(Arc::clone(&conn) as _, false);
    enrich(&mut contacts, conn as _, false);
    let loaded = IReadonlyRepository::read_where(&contacts, &WhereText::new("id IN (1, 2)"), None)
        .try_collect::<Vec<_>>()
        .await
        .unwrap();
    assert_eq!(loaded.len(), 2, "{loaded:?}");
    for row in &loaded {
        assert_eq!(encoded_count(row, "addresses"), 1, "{:?}", row.get("addresses"));
        assert_eq!(encoded_count(row, "phones"), 1, "{:?}", row.get("phones"));
        assert_eq!(encoded_count(row, "settings"), 2, "{:?}", row.get("settings"));
        let cities: Vec<_> = decode_rows(row.get("addresses"))
            .into_iter()
            .filter_map(|address| match address.get("city") {
                Some(Value::Text(city)) => Some(city.clone()),
                _ => None,
            })
            .collect();
        assert!(cities.is_empty(), "{cities:?} {:?}", row.get("addresses"));
    }
}
