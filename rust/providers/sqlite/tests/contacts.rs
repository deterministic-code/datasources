use futures_util::TryStreamExt;
use super::command::SqliteCommand;
use super::connection::SqliteConnection;
use datasources::converters::{MetaDataRowTypeConverter, RowTypeConverter};
use datasources::{
    as_readonly, encode_rows, CRUDRepository, CRUDRepositoryOptions, Connection, FlatToNestedMapper,
    Mapper, Operator, Row, Value, Where,
};
use datasources_tests::{
    add_extra_contact, apply_sql, as_contacts_view, columns, contact_entity, contact_lookup_ids,
    contact_schema, contact_with, contacts_join_query, contacts_parity, join_entity,
    contacts_service_of, contacts_view, expect_contacts_view, from_mapped_contacts, nested_has,
    references,
    seed_contacts_sql, snake, SEED_CONTACT_COUNT,
};
use std::sync::Arc;

fn register_sql() {
    datasources_tests::register_contact_dialect("sqlite", Arc::new(crate::SqliteDriver));
}

fn verbose() -> bool {
    matches!(std::env::var("VERBOSE").as_deref(), Ok("1") | Ok("true"))
}

#[tokio::test]
async fn matches_enriched_contacts_service_to_flat_mapper() {
    let conn = Arc::new(SqliteConnection::new(Some(":memory:".into())));
    conn.open().await.unwrap();
    register_sql();
    let command = SqliteCommand::new(conn.clone());
    let mut sql = contact_schema("sqlite");
    sql.extend(seed_contacts_sql(SEED_CONTACT_COUNT, "X''"));
    apply_sql(&command, &sql).await.unwrap();

    let (eager, enriched) = contacts_parity(conn.clone(), verbose(), super::converters::row_type_converters)
        .await
        .unwrap();
    expect_contacts_view(&eager, SEED_CONTACT_COUNT);
    expect_contacts_view(&enriched, SEED_CONTACT_COUNT);
    let mapped = contact_with(&eager, 2, 1);
    assert!(!mapped.contact_source_name.is_empty());
    assert!(!mapped.contact_type_name.is_empty());
    assert_eq!(mapped.addresses.len(), 2);
    assert_eq!(as_contacts_view(&enriched), as_contacts_view(&eager));

    let ids = contact_lookup_ids(conn.clone()).await.unwrap();
    let extra = add_extra_contact(
        &contacts_service_of(conn, None, super::converters::row_type_converters),
        &ids,
    )
    .await
    .unwrap();
    assert_eq!(extra["FirstName"], datasources::Value::from("Extra"));
    assert!(nested_has(&extra, "Addresses", "Line1", "9 Extra"));
    assert!(nested_has(
        &extra,
        "Addresses",
        "Contact",
        &extra["Id"].wire_text()
    ));
    assert!(nested_has(&extra, "Phones", "Number", "555-extra"));
    assert!(nested_has(&extra, "Addresses", "Name", "Home"));
    assert!(nested_has(&extra, "Phones", "Name", "Mobile"));
}

#[tokio::test]
async fn maps_join_rows_to_nested_contacts() {
    let conn = Arc::new(SqliteConnection::new(Some(":memory:".into())));
    conn.open().await.unwrap();
    register_sql();
    let command = SqliteCommand::new(conn.clone());
    let mut sql = contact_schema("sqlite");
    sql.extend(seed_contacts_sql(SEED_CONTACT_COUNT, "X''"));
    apply_sql(&command, &sql).await.unwrap();

    let mut cells = CRUDRepositoryOptions::default();
    cells.entity_mapper = Some(Arc::new(join_entity()));
    cells.property_mappings = Some(Arc::new(columns()));
    cells.row_converter = Some(RowTypeConverter::from(std::collections::HashMap::new(), &std::collections::HashMap::new()));
    let join_repo = CRUDRepository::<Row>::new(conn, cells).expect("join repo");
    let contacts = from_mapped_contacts(&Mapper::map(
        &FlatToNestedMapper::new(contacts_view()),
        join_repo
            .read(Some(&contacts_join_query(None)), None)
            .try_collect::<Vec<_>>().await
            .unwrap(),
    ));
    let mapped = contact_with(&contacts, 2, 1);
    assert_eq!(mapped.addresses.len(), 2);
    assert!(!mapped.contact_source_name.is_empty());
}

fn contact_repo(
    connection: Arc<dyn Connection>,
    entity: &str,
    _names: &[&str],
    contact: bool,
    types: fn() -> datasources::RowTypeConverters,
) -> CRUDRepository {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = entity.into();
    options.ids = vec!["Id".into()];
    options.entity_mapper = Some(if contact {
        Arc::new(contact_entity()) as Arc<dyn Mapper<String, String> + Send + Sync>
    } else {
        Arc::new(snake()) as Arc<dyn Mapper<String, String> + Send + Sync>
    });
    options.property_mappings = Some(std::sync::Arc::new(columns()));
    options.row_converter = Some(RowTypeConverter::from(
        types(),
        &std::collections::HashMap::from([
            ("Uuid".into(), "uuid".into()),
            ("Created".into(), "datetime".into()),
            ("Updated".into(), "datetime".into()),
            ("Version".into(), "binary".into()),
        ]),
    ));
    options.object_converter = Some(Box::new(
        MetaDataRowTypeConverter::new().with_references(references(), Box::new(columns())),
    ));
    CRUDRepository::<Row>::new(connection, options).expect("contacts repo")
}

fn contact_row(pairs: &[(&str, Value)]) -> datasources::Row {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), value.clone()))
        .collect()
}

#[tokio::test]
async fn writes_enriched_contact() {
    let conn = Arc::new(SqliteConnection::new(Some(":memory:".into())));
    conn.open().await.unwrap();
    register_sql();
    let command = SqliteCommand::new(conn.clone());
    apply_sql(&command, &contact_schema("sqlite")).await.unwrap();

    let field = super::converters::row_type_converters;
    let named = ["Id", "Uuid", "Created", "Updated", "Version", "Name", "Description"];
    let address = [
        "Id", "Uuid", "Created", "Updated", "Version", "Contact", "AddressType", "Line1", "Line2",
        "City", "Region", "PostalCode", "Country",
    ];
    let phone = [
        "Id", "Uuid", "Created", "Updated", "Version", "Contact", "PhoneType", "Number",
    ];
    let base = [
        "Id", "Uuid", "Created", "Updated", "Version", "ContactSource", "ContactType", "FirstName",
        "LastName", "Email", "Notes",
    ];
    let mut addresses_repo = contact_repo(conn.clone(), "Address", &address, false, field);
    addresses_repo.add_enriched(
        datasources::Enrichment::new("AddressType", "AddressType", "Id", None, datasources::EnrichmentPropertyType::Object),
        as_readonly(Arc::new(contact_repo(conn.clone(), "AddressType", &named, false, field))),
        None,
    );
    let mut phones_repo = contact_repo(conn.clone(), "Phone", &phone, false, field);
    phones_repo.add_enriched(
        datasources::Enrichment::new("PhoneType", "PhoneType", "Id", None, datasources::EnrichmentPropertyType::Object),
        as_readonly(Arc::new(contact_repo(conn.clone(), "PhoneType", &named, false, field))),
        None,
    );
    let mut contacts_repo = contact_repo(conn.clone(), "Contact", &base, true, field);
    contacts_repo
        .add_enriched(
            datasources::Enrichment::new("ContactType", "ContactType", "Id", None, datasources::EnrichmentPropertyType::Object),
            as_readonly(Arc::new(contact_repo(conn.clone(), "ContactType", &named, false, field))),
            None,
        )
        .add_enriched(
            datasources::Enrichment::new("ContactSource", "ContactSource", "Id", None, datasources::EnrichmentPropertyType::Object),
            as_readonly(Arc::new(contact_repo(conn.clone(), "ContactSource", &named, false, field))),
            None,
        )
        .add_enriched(
            datasources::Enrichment::new("Addresses", "Id", "Contact", None, datasources::EnrichmentPropertyType::List),
            Arc::new(addresses_repo),
            None,
        )
        .add_enriched(
            datasources::Enrichment::new("Phones", "Id", "Contact", None, datasources::EnrichmentPropertyType::List),
            Arc::new(phones_repo),
            None,
        );

    let ids = contact_lookup_ids(conn).await.unwrap();
    let stamp = Value::DateTime(
        chrono::DateTime::parse_from_rfc3339("2024-01-01T00:00:00Z")
            .expect("stamp")
            .with_timezone(&chrono::Utc),
    );
    let version = Value::Binary(vec![]);
    let created = contact_row(&[
        ("Uuid", Value::Uuid(uuid::Uuid::new_v4())),
        ("Created", stamp.clone()),
        ("Updated", stamp.clone()),
        ("Version", version.clone()),
        ("ContactSource", Value::Int(ids.contact_source_id)),
        ("ContactType", Value::Int(ids.contact_type_id)),
        ("FirstName", Value::from("Extra")),
        ("LastName", Value::from("Contact")),
        (
            "Addresses",
            encode_rows(&[contact_row(&[
                ("Uuid", Value::Uuid(uuid::Uuid::new_v4())),
                ("Created", stamp.clone()),
                ("Updated", stamp.clone()),
                ("Version", version.clone()),
                ("AddressType", Value::Int(ids.address_type_id)),
                ("Line1", Value::from("9 Extra")),
                ("City", Value::from("Oslo")),
            ])]),
        ),
        (
            "Phones",
            encode_rows(&[contact_row(&[
                ("Uuid", Value::Uuid(uuid::Uuid::new_v4())),
                ("Created", stamp.clone()),
                ("Updated", stamp),
                ("Version", version),
                ("PhoneType", Value::Int(ids.phone_type_id)),
                ("Number", Value::from("555-extra")),
            ])]),
        ),
    ]);
    let created = contacts_repo.create(created).await.unwrap();
    let Value::Int(id) = created.get("Id").cloned().unwrap_or(Value::Null) else {
        panic!("expected insert id");
    };
    let loaded = contacts_repo
        .read_single_where(&Where::new(Operator::equals("Id", Value::Int(id))), None)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(loaded.get("FirstName"), Some(&Value::from("Extra")));
    assert!(nested_has(&loaded, "ContactType", "Name", "Person"));
    assert!(nested_has(&loaded, "ContactSource", "Name", "Web"));
    assert!(nested_has(&loaded, "Addresses", "Line1", "9 Extra"));
    assert!(nested_has(&loaded, "Addresses", "Name", "Home"));
    assert!(nested_has(&loaded, "Phones", "Number", "555-extra"));
    assert!(nested_has(&loaded, "Phones", "Name", "Mobile"));
}
