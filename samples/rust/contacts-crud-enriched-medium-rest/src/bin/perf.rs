use chrono::{DateTime, Utc};
use datasources::{
    decode_rows, encode_rows, BatchCommandIBulkWriteStrategy, BulkCRUDRepository, CRUDRepository,
    CreateBulkCreateStoredProcedureStatement, CreateBulkDeleteStoredProcedureStatement,
    CreateBulkUpdateStoredProcedureStatement, RoutineParameter,
    CRUDRepositoryOptions, Connection, DictionaryMapper, Enrichment, EnrichmentPropertyType,
    FlatToNestedMapper, HashsetOptimizedReadonlyEnrichmentStrategy, IReadonlyRepository, Join,
    MappedValue, Mapper, Native, Result, Row, RowTypeConverter, SelectStatement,
    SelectStatementOptions,     StoredProcedureBulkWriteStrategy, TypeMap, TypeMapField, TypeMapGroup, Value, WhereText,
};
use futures_util::TryStreamExt;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

#[derive(Deserialize)]
#[allow(dead_code)]
struct SeedStamp {
    id: i64,
    uuid: String,
    created: String,
    updated: String,
    version: Vec<u8>,
}

#[derive(Deserialize)]
struct SeedAddress {
    #[serde(flatten)]
    stamp: SeedStamp,
    #[serde(rename = "addressTypeId")]
    address_type_id: i64,
    line1: String,
    city: String,
}

#[derive(Deserialize)]
struct SeedPhone {
    #[serde(flatten)]
    stamp: SeedStamp,
    #[serde(rename = "phoneTypeId")]
    phone_type_id: i64,
    number: String,
    label: String,
}

#[derive(Deserialize)]
struct SeedContact {
    #[serde(flatten)]
    stamp: SeedStamp,
    #[serde(rename = "contactSourceId")]
    contact_source_id: i64,
    #[serde(rename = "firstName")]
    first_name: String,
    #[serde(rename = "lastName")]
    last_name: String,
    email: String,
    notes: Option<String>,
    addresses: Vec<SeedAddress>,
    phones: Vec<SeedPhone>,
    settings: HashMap<String, String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let provider = env("PROVIDER", "sqlite");
    let strategy_name = env("PERF_STRATEGY", "batch");
    let rows = env("PERF_ROWS", "1000").parse::<i64>().expect("rows");
    let chunk = env("PERF_CHUNK", "500").parse::<usize>().expect("chunk");
    let url = env(
        "DATASOURCE_URL",
        &format!(
            "sqlite:///{}",
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("perf.sqlite").display()
        ),
    );
    let reading = env("PERF_PHASE", "write") == "read";
    let batched = strategy_name == "batch" || strategy_name == "procedure" && provider == "sqlite";
    let mut options = HashMap::new();
    options.insert("DATASOURCE_URL".into(), url);
    options.insert("PROVIDER".into(), provider.clone());
    datasources::register("sqlite", Arc::new(datasources_sqlite::SqliteDriver));
    datasources::register("mysql", Arc::new(datasources_mysql::MysqlDriver));
    datasources::register("postgres", Arc::new(datasources_postgres::PostgresDriver));
    let ds = datasources::create(Some(&options))?;
    let connection = ds.create_connection().await?;
    connection.open().await?;
    if !reading {
        schema(connection.create_command().as_ref()).await?;
        if strategy_name == "procedure" && provider != "sqlite" {
            procedures(connection.create_command().as_ref()).await?;
        }
    }
    let settings_repo = Arc::new(repo(
        Arc::clone(&connection),
        &strategy_name,
        batched,
        "ContactSettings",
        "contact_settings",
        &[("contactId", "contact_id")],
        &["contactId", "key", "value"],
        &["contactId", "key"],
        "bulk_create_setting",
        "bulk_update_setting",
        "bulk_delete_setting",
    )?);
    let addresses_repo = Arc::new(repo(
        Arc::clone(&connection),
        &strategy_name,
        batched,
        "Address",
        "addresses",
        &[("contactId", "contact_id"), ("addressTypeId", "address_type_id")],
        &["id", "uuid", "created", "updated", "version", "contactId", "addressTypeId", "line1", "city"],
        &["id"],
        "bulk_create_address",
        "bulk_update_address",
        "bulk_delete_address",
    )?);
    let phones_repo = Arc::new(repo(
        Arc::clone(&connection),
        &strategy_name,
        batched,
        "Phone",
        "phones",
        &[("contactId", "contact_id"), ("phoneTypeId", "phone_type_id")],
        &["id", "uuid", "created", "updated", "version", "contactId", "phoneTypeId", "number", "label"],
        &["id"],
        "bulk_create_phone",
        "bulk_update_phone",
        "bulk_delete_phone",
    )?);
    let mut contacts_repo = repo(
        Arc::clone(&connection),
        &strategy_name,
        batched,
        "Contact",
        "contacts",
        &[
            ("contactSourceId", "contact_source_id"),
            ("firstName", "first_name"),
            ("lastName", "last_name"),
        ],
        &[
            "id",
            "uuid",
            "created",
            "updated",
            "version",
            "contactSourceId",
            "firstName",
            "lastName",
            "email",
            "notes",
        ],
        &["id"],
        "bulk_create_contact",
        "bulk_update_contact",
        "bulk_delete_contact",
    )?;
    enrich(&mut contacts_repo, &addresses_repo, &phones_repo, &settings_repo, None);
    let contacts_repo = Arc::new(contacts_repo);
    let mut create_ms = 0.0;
    let mut update_ms = 0.0;
    let mut related = env("PERF_RELATED", "10").parse::<i64>().expect("related");
    let total;
    if !reading {
        let mut contacts = load_contacts(rows);
        related = related_count(&contacts[0]);
        let children: Vec<(Value, Value, Value)> = contacts
            .iter()
            .map(|contact| {
                (
                    contact.get("addresses").cloned().unwrap_or(Value::Null),
                    contact.get("phones").cloned().unwrap_or(Value::Null),
                    contact.get("settings").cloned().unwrap_or(Value::Null),
                )
            })
            .collect();
        let create_started = Instant::now();
        if batched {
            for batch in contacts.chunks_mut(chunk) {
                contacts_repo.create_bulk(batch).await?;
            }
        } else {
            contacts_repo.create_bulk(&mut contacts).await?;
        }
        create_ms = create_started.elapsed().as_secs_f64() * 1000.0;
        for (contact, (addresses, phones, settings)) in contacts.iter_mut().zip(children) {
            restore_child(contact, "addresses", addresses);
            restore_child(contact, "phones", phones);
            restore_child(contact, "settings", settings);
        }
        let n = contacts.len() as i64;
        let counts = serde_json::json!({
            "contacts": count(connection.as_ref(), "contacts").await?,
            "addresses": count(connection.as_ref(), "addresses").await?,
            "phones": count(connection.as_ref(), "phones").await?,
            "settings": count(connection.as_ref(), "contact_settings").await?,
        });
        if counts["contacts"] != n || counts["addresses"] != n * related || counts["phones"] != n * related || counts["settings"] != n * related
        {
            return Err(datasources::DatasourceError::message(format!("create count {counts}")));
        }
        for contact in &mut contacts {
            contact.insert("notes".into(), Value::from("updated"));
            mutate_children(contact, "addresses", "city", "City");
            mutate_children(contact, "phones", "label", "w");
            mutate_children(contact, "settings", "value", "dark");
        }
        let update_started = Instant::now();
        if batched {
            for batch in contacts.chunks_mut(chunk) {
                contacts_repo.update_bulk(batch, None).await?;
            }
        } else {
            contacts_repo.update_bulk(&contacts, None).await?;
        }
        update_ms = update_started.elapsed().as_secs_f64() * 1000.0;
        total = n;
    } else {
        total = count(connection.as_ref(), "contacts").await?;
        if total == 0 {
            return Err(datasources::DatasourceError::message(
                "read store is empty; run npm run test:perf first",
            ));
        }
    }
    let counts = serde_json::json!({
        "contacts": count(connection.as_ref(), "contacts").await?,
        "addresses": count(connection.as_ref(), "addresses").await?,
        "phones": count(connection.as_ref(), "phones").await?,
        "settings": count(connection.as_ref(), "contact_settings").await?,
    });
    let mut hashset_repo = repo(
        Arc::clone(&connection),
        &strategy_name,
        batched,
        "Contact",
        "contacts",
        &[
            ("contactSourceId", "contact_source_id"),
            ("firstName", "first_name"),
            ("lastName", "last_name"),
        ],
        &[
            "id",
            "uuid",
            "created",
            "updated",
            "version",
            "contactSourceId",
            "firstName",
            "lastName",
            "email",
            "notes",
        ],
        &["id"],
        "bulk_create_contact",
        "bulk_update_contact",
        "bulk_delete_contact",
    )?;
    let hashset = Arc::new(HashsetOptimizedReadonlyEnrichmentStrategy);
    enrich(
        &mut hashset_repo,
        &addresses_repo,
        &phones_repo,
        &settings_repo,
        Some(hashset),
    );
    let hashset_repo = Arc::new(hashset_repo);
    let join_repo = join_repo(Arc::clone(&connection))?;
    let reads = if reading {
        Some(profile_reads(contacts_repo.as_ref(), hashset_repo.as_ref(), &join_repo, total as usize, related as usize).await?)
    } else {
        None
    };
    println!(
        "{}",
        serde_json::json!({
            "sample": "contacts-crud-enriched-medium-rest",
            "language": "rust",
            "provider": provider,
            "strategy": strategy_name,
            "rows": total,
            "chunk": if batched { chunk.min(total as usize) } else { total as usize },
            "createMs": create_ms,
            "updateMs": update_ms,
            "createPerSec": if create_ms == 0.0 { 0.0 } else { total as f64 / (create_ms / 1000.0) },
            "updatePerSec": if update_ms == 0.0 { 0.0 } else { total as f64 / (update_ms / 1000.0) },
            "counts": counts,
            "reads": reads,
        })
    );
    let _ = connection.close().await;
    Ok(())
}

fn enrich(
    contacts: &mut BulkCRUDRepository,
    addresses: &Arc<BulkCRUDRepository>,
    phones: &Arc<BulkCRUDRepository>,
    settings: &Arc<BulkCRUDRepository>,
    strategy: Option<Arc<dyn datasources::ReadonlyEnrichmentStrategy<Row>>>,
) {
    contacts
        .add_enriched(
            Enrichment::new("addresses", "id", "contactId", None, EnrichmentPropertyType::List),
            Arc::clone(addresses),
            strategy.clone(),
        )
        .add_enriched(
            Enrichment::new("phones", "id", "contactId", None, EnrichmentPropertyType::List),
            Arc::clone(phones),
            strategy.clone(),
        )
        .add_enriched(
            Enrichment::new(
                "settings",
                "id",
                "contactId",
                Some("value".into()),
                EnrichmentPropertyType::Dictionary,
            )
            .with_dictionary_key("key"),
            Arc::clone(settings),
            strategy,
        );
}

async fn procedures(command: &dyn datasources::Command) -> Result<()> {
    let contact = vec![
        RoutineParameter::new("uuid", "string"),
        RoutineParameter::new("created", "datetime"),
        RoutineParameter::new("updated", "datetime"),
        RoutineParameter::new("version", "binary"),
        RoutineParameter::new("contact_source_id", "int"),
        RoutineParameter::new("first_name", "string"),
        RoutineParameter::new("last_name", "string"),
        RoutineParameter::new("email", "string"),
        RoutineParameter::new("notes", "string"),
    ];
    let address = vec![
        RoutineParameter::new("uuid", "string"),
        RoutineParameter::new("created", "datetime"),
        RoutineParameter::new("updated", "datetime"),
        RoutineParameter::new("version", "binary"),
        RoutineParameter::new("contact_id", "int"),
        RoutineParameter::new("address_type_id", "int"),
        RoutineParameter::new("line1", "string"),
        RoutineParameter::new("city", "string"),
    ];
    let phone = vec![
        RoutineParameter::new("uuid", "string"),
        RoutineParameter::new("created", "datetime"),
        RoutineParameter::new("updated", "datetime"),
        RoutineParameter::new("version", "binary"),
        RoutineParameter::new("contact_id", "int"),
        RoutineParameter::new("phone_type_id", "int"),
        RoutineParameter::new("number", "string"),
        RoutineParameter::new("label", "string"),
    ];
    let settings = vec![
        RoutineParameter::new("contact_id", "int"),
        RoutineParameter::new("key", "string"),
        RoutineParameter::new("value", "string"),
    ];
    let id = RoutineParameter::new("id", "int");
    bulk(command, "contact", "contacts", contact.clone(), with_id(&id, &contact), "id", "int", true, &[]).await?;
    bulk(command, "address", "addresses", address.clone(), with_id(&id, &address), "id", "int", true, &[]).await?;
    bulk(command, "phone", "phones", phone.clone(), with_id(&id, &phone), "id", "int", true, &[]).await?;
    bulk(command, "setting", "contact_settings", settings.clone(), settings, "contact_id", "int", false, &["contact_id", "key"]).await
}

fn with_id(id: &RoutineParameter, columns: &[RoutineParameter]) -> Vec<RoutineParameter> {
    let mut update = vec![id.clone()];
    update.extend(columns.iter().cloned());
    update
}

async fn bulk(
    command: &dyn datasources::Command,
    stem: &str,
    table: &str,
    create: Vec<RoutineParameter>,
    update: Vec<RoutineParameter>,
    key: &str,
    key_type: &str,
    returns_ids: bool,
    match_keys: &[&str],
) -> Result<()> {
    let payload = RoutineParameter::new("payload", "payload");
    let keys: Vec<&str> = if match_keys.is_empty() { vec![key] } else { match_keys.to_vec() };
    let remove = keys
        .iter()
        .map(|name| {
            update
                .iter()
                .find(|column| column.name == *name)
                .cloned()
                .unwrap_or_else(|| panic!("{name}"))
        })
        .collect();
    command
        .execute_statement(
            &CreateBulkCreateStoredProcedureStatement::new(
                format!("bulk_create_{stem}"),
                table,
                create,
                payload.clone(),
                key,
                key_type,
            )
            .with_returns_ids(returns_ids),
            None,
        )
        .await?;
    let mut update_statement = CreateBulkUpdateStoredProcedureStatement::new(
        format!("bulk_update_{stem}"),
        table,
        update,
        payload.clone(),
        key,
        key_type,
    );
    if !match_keys.is_empty() {
        update_statement = update_statement.with_match(match_keys);
    }
    command.execute_statement(&update_statement, None).await?;
    let mut delete_statement = CreateBulkDeleteStoredProcedureStatement::new(
        format!("bulk_delete_{stem}"),
        table,
        remove,
        payload,
        key,
        key_type,
    );
    if !match_keys.is_empty() {
        delete_statement = delete_statement.with_match(match_keys);
    }
    command.execute_statement(&delete_statement, None).await?;
    Ok(())
}

async fn schema(command: &dyn datasources::Command) -> Result<()> {
    let contacts = [
        datasources::Column::new("id", "int").identity(),
        datasources::Column::new("uuid", "string"),
        datasources::Column::new("created", "datetime"),
        datasources::Column::new("updated", "datetime"),
        datasources::Column::new("version", "binary"),
        datasources::Column::new("contact_source_id", "int"),
        datasources::Column::new("first_name", "string"),
        datasources::Column::new("last_name", "string"),
        datasources::Column::new("email", "string"),
        datasources::Column::new("notes", "string"),
    ];
    let addresses = [
        datasources::Column::new("id", "int").identity(),
        datasources::Column::new("uuid", "string"),
        datasources::Column::new("created", "datetime"),
        datasources::Column::new("updated", "datetime"),
        datasources::Column::new("version", "binary"),
        datasources::Column::new("contact_id", "int"),
        datasources::Column::new("address_type_id", "int"),
        datasources::Column::new("line1", "string"),
        datasources::Column::new("city", "string"),
    ];
    let phones = [
        datasources::Column::new("id", "int").identity(),
        datasources::Column::new("uuid", "string"),
        datasources::Column::new("created", "datetime"),
        datasources::Column::new("updated", "datetime"),
        datasources::Column::new("version", "binary"),
        datasources::Column::new("contact_id", "int"),
        datasources::Column::new("phone_type_id", "int"),
        datasources::Column::new("number", "string"),
        datasources::Column::new("label", "string"),
    ];
    let settings = [
        datasources::Column::new("contact_id", "int"),
        datasources::Column::new("key", "string").field(datasources::SpecField {
            type_name: "string".into(),
            size: Some(datasources::FieldSize::Length(64)),
            ..Default::default()
        }),
        datasources::Column::new("value", "string"),
    ];
    let contacts_pk = [datasources::PrimaryKey::new("contacts_pk", &["id"])];
    let addresses_pk = [datasources::PrimaryKey::new("addresses_pk", &["id"])];
    let phones_pk = [datasources::PrimaryKey::new("phones_pk", &["id"])];
    let key = [datasources::PrimaryKey::new(
        "contact_settings_pk",
        &["contact_id", "key"],
    )];
    command
        .execute_statement(&datasources::CreateTableStatement::new("contacts", &contacts, &contacts_pk), None)
        .await?;
    command
        .execute_statement(&datasources::CreateTableStatement::new("addresses", &addresses, &addresses_pk), None)
        .await?;
    command
        .execute_statement(&datasources::CreateTableStatement::new("phones", &phones, &phones_pk), None)
        .await?;
    command
        .execute_statement(&datasources::CreateTableStatement::new("contact_settings", &settings, &key), None)
        .await?;
    Ok(())
}

fn repo(
    connection: Arc<dyn Connection>,
    strategy_name: &str,
    batched: bool,
    entity: &str,
    table: &str,
    properties: &[(&str, &str)],
    columns: &[&str],
    ids: &[&str],
    create: &str,
    update: &str,
    delete: &str,
) -> Result<BulkCRUDRepository> {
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
    options.row_converter = Some(RowTypeConverter::new(HashMap::new()));
    match strategy_name {
        "single" => BulkCRUDRepository::new(connection, options),
        _ if batched => BulkCRUDRepository::with_strategy(
            connection,
            options,
            Arc::new(BatchCommandIBulkWriteStrategy::new()),
        ),
        "procedure" => BulkCRUDRepository::with_strategy(
            connection,
            options,
            Arc::new(StoredProcedureBulkWriteStrategy::new(create, update, delete)),
        ),
        other => Err(datasources::DatasourceError::message(other)),
    }
}

fn join_repo(connection: Arc<dyn Connection>) -> Result<CRUDRepository> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Contact".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("Contact".into(), "contacts".into()),
        ("Address".into(), "addresses".into()),
        ("Phone".into(), "phones".into()),
        ("ContactSettings".into(), "contact_settings".into()),
    ])));
    options.property_mappings = Some(Arc::new(DictionaryMapper::new([
        ("firstName".to_string(), "first_name".to_string()),
        ("contactId".to_string(), "contact_id".to_string()),
    ])));
    CRUDRepository::<Row>::new(connection, options)
}

fn load_contacts(rows: i64) -> Vec<Row> {
    if let Ok(path) = std::env::var("PERF_DATA") {
        let seed: Vec<SeedContact> = serde_json::from_str(&std::fs::read_to_string(path).expect("data")).expect("json");
        return seed.into_iter().map(contact_from_seed).collect();
    }
    let each = env("PERF_RELATED", "10").parse::<i64>().expect("related");
    (1..=rows)
        .map(|id| {
            let created = DateTime::parse_from_rfc3339("2024-01-01T00:00:00.000Z")
                .expect("created")
                .with_timezone(&Utc);
            let addresses = (0..each)
                .map(|n| {
                    let child = (id - 1) * each + n + 1;
                    stamp_row(child, format!("a{child}"), created, &[
                        ("addressTypeId", Value::Int(1)),
                        ("line1", Value::from("1 Main")),
                        ("city", Value::from("Town")),
                    ])
                })
                .collect::<Vec<_>>();
            let phones = (0..each)
                .map(|n| {
                    let child = (id - 1) * each + n + 1;
                    stamp_row(child, format!("p{child}"), created, &[
                        ("phoneTypeId", Value::Int(1)),
                        ("number", Value::from("5550000")),
                        ("label", Value::from("m")),
                    ])
                })
                .collect::<Vec<_>>();
            let settings = (0..each)
                .map(|n| {
                    let mut row = Row::new();
                    row.insert("key".into(), Value::from(format!("k{n}")));
                    row.insert("value".into(), Value::from("light"));
                    row
                })
                .collect::<Vec<_>>();
            let mut contact = stamp_row(id, format!("00000000-0000-0000-0000-{id:012x}"), created, &[
                ("contactSourceId", Value::Int(1)),
                ("firstName", Value::from(format!("First{id}"))),
                ("lastName", Value::from(format!("Last{id}"))),
                ("email", Value::from(format!("c{id}@ex.test"))),
                ("notes", Value::from("")),
            ]);
            contact.insert("addresses".into(), encode_rows(&addresses));
            contact.insert("phones".into(), encode_rows(&phones));
            contact.insert("settings".into(), encode_rows(&settings));
            contact
        })
        .collect()
}

fn contact_from_seed(seed: SeedContact) -> Row {
    let created = parse_date(&seed.stamp.created);
    let addresses = seed
        .addresses
        .into_iter()
        .map(|address| {
            stamp_row(address.stamp.id, address.stamp.uuid, parse_date(&address.stamp.created), &[
                ("addressTypeId", Value::Int(address.address_type_id)),
                ("line1", Value::from(address.line1)),
                ("city", Value::from(address.city)),
            ])
        })
        .collect::<Vec<_>>();
    let phones = seed
        .phones
        .into_iter()
        .map(|phone| {
            stamp_row(phone.stamp.id, phone.stamp.uuid, parse_date(&phone.stamp.created), &[
                ("phoneTypeId", Value::Int(phone.phone_type_id)),
                ("number", Value::from(phone.number)),
                ("label", Value::from(phone.label)),
            ])
        })
        .collect::<Vec<_>>();
    let settings = seed
        .settings
        .into_iter()
        .map(|(key, value)| {
            let mut row = Row::new();
            row.insert("key".into(), Value::from(key));
            row.insert("value".into(), Value::from(value));
            row
        })
        .collect::<Vec<_>>();
    let mut contact = stamp_row(
        seed.stamp.id,
        seed.stamp.uuid,
        created,
        &[
            ("contactSourceId", Value::Int(seed.contact_source_id)),
            ("firstName", Value::from(seed.first_name)),
            ("lastName", Value::from(seed.last_name)),
            ("email", Value::from(seed.email)),
            ("notes", Value::from(seed.notes.unwrap_or_default())),
        ],
    );
    contact.insert("addresses".into(), encode_rows(&addresses));
    contact.insert("phones".into(), encode_rows(&phones));
    contact.insert("settings".into(), encode_rows(&settings));
    contact
}

fn stamp_row(id: i64, uuid: String, created: DateTime<Utc>, extra: &[(&str, Value)]) -> Row {
    let mut row = Row::new();
    row.insert("id".into(), Value::Int(id));
    row.insert("uuid".into(), Value::from(uuid));
    row.insert("created".into(), Value::DateTime(created));
    row.insert("updated".into(), Value::DateTime(created));
    row.insert("version".into(), Value::Binary(vec![1]));
    for (name, value) in extra {
        row.insert((*name).into(), value.clone());
    }
    row
}

fn parse_date(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .unwrap_or_else(|_| DateTime::parse_from_rfc3339("2024-01-01T00:00:00.000Z").expect("date"))
        .with_timezone(&Utc)
}

fn mutate_children(parent: &mut Row, field: &str, key: &str, value: &str) {
    let mut children = decode_rows(parent.get(field));
    for child in &mut children {
        child.insert(key.into(), Value::from(value));
    }
    parent.insert(field.into(), encode_rows(&children));
}

fn related_count(contact: &Row) -> i64 {
    decode_rows(contact.get("addresses")).len() as i64
}

fn restore_child(contact: &mut Row, field: &str, value: Value) {
    if decode_rows(contact.get(field)).is_empty() {
        contact.insert(field.into(), value);
    }
}

async fn time<F, Fut>(work: F) -> Result<f64>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<()>>,
{
    let started = Instant::now();
    work().await?;
    Ok(started.elapsed().as_secs_f64() * 1000.0)
}

async fn count(connection: &dyn Connection, table: &str) -> Result<i64> {
    let reader = connection
        .create_command()
        .execute_reader_native(&Native::new(format!("SELECT COUNT(*) AS n FROM {table}")), None)
        .await?;
    reader.next().await?;
    match reader.current().and_then(|row| row.get("n").cloned()) {
        Some(Value::Int(n)) => Ok(n),
        Some(Value::Text(text)) => Ok(text.parse().unwrap_or(0)),
        _ => Ok(0),
    }
}

async fn profile_reads(
    contacts_repo: &BulkCRUDRepository,
    hashset_repo: &BulkCRUDRepository,
    join_repo: &CRUDRepository,
    total: usize,
    related: usize,
) -> Result<serde_json::Value> {
    let items = env("PERF_READ_ITEMS", "100").parse::<usize>().expect("items").min(total);
    let iters = env("PERF_READ_ITERS", "5").parse::<usize>().expect("iters");
    let mut state = 42u32;
    let mapper = FlatToNestedMapper::new(TypeMap::new(
        "id",
        vec![
            ("id".into(), TypeMapField::column("id")),
            ("firstName".into(), TypeMapField::column("firstName")),
            (
                "addresses".into(),
                TypeMapField::Group(TypeMapGroup::new(
                    "addressId",
                    vec![("id".into(), TypeMapField::column("addressId"))],
                )),
            ),
            (
                "phones".into(),
                TypeMapField::Group(TypeMapGroup::new(
                    "phoneId",
                    vec![("id".into(), TypeMapField::column("phoneId"))],
                )),
            ),
            (
                "settings".into(),
                TypeMapField::Group(TypeMapGroup::new(
                    "settingKey",
                    vec![
                        ("key".into(), TypeMapField::column("settingKey")),
                        ("value".into(), TypeMapField::column("settingValue")),
                    ],
                )),
            ),
        ],
    ));
    let mut times: HashMap<&str, HashMap<&str, Vec<f64>>> = ["default", "hashset", "flat"]
        .into_iter()
        .map(|mode| (mode, ["ids", "where", "firstName"].into_iter().map(|shape| (shape, Vec::new())).collect()))
        .collect();
    run_reads(contacts_repo, hashset_repo, join_repo, &mapper, sample(&mut state, total, items, 0), related, false).await?;
    for iter in 0..iters {
        let measured = run_reads(
            contacts_repo,
            hashset_repo,
            join_repo,
            &mapper,
            sample(&mut state, total, items, iter),
            related,
            iter == 0,
        )
        .await?;
        for (mode, shapes) in measured {
            for (shape, ms) in shapes {
                times.get_mut(mode).expect("mode").get_mut(shape).expect("shape").push(ms);
            }
        }
    }
    Ok(serde_json::json!({
        "default": summary(&times["default"], items),
        "hashset": summary(&times["hashset"], items),
        "flat": summary(&times["flat"], items),
    }))
}

fn summary(shapes: &HashMap<&str, Vec<f64>>, items: usize) -> serde_json::Value {
    let cell = |shape: &str| {
        let ms = median(&shapes[shape]);
        serde_json::json!({ "ms": ms, "perSec": items as f64 / (ms / 1000.0) })
    };
    serde_json::json!({ "ids": cell("ids"), "where": cell("where"), "firstName": cell("firstName") })
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).unwrap());
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        sorted[mid]
    } else {
        (sorted[mid - 1] + sorted[mid]) / 2.0
    }
}

fn sample(state: &mut u32, total: usize, items: usize, iter: usize) -> (Vec<i64>, i64) {
    let mut ids: Vec<i64> = (1..=total as i64).collect();
    for i in 0..items {
        let swap = i + ((next(state) * (total - i) as f64) as usize);
        ids.swap(i, swap);
    }
    ids.truncate(items);
    let lo = if items >= total { 0 } else { (iter * items) % (total - items + 1) } as i64;
    (ids, lo)
}

fn next(state: &mut u32) -> f64 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    *state as f64 / 4294967296.0
}

async fn run_reads(
    contacts_repo: &BulkCRUDRepository,
    hashset_repo: &BulkCRUDRepository,
    join_repo: &CRUDRepository,
    mapper: &FlatToNestedMapper,
    sample: (Vec<i64>, i64),
    related: usize,
    check: bool,
) -> Result<HashMap<&'static str, HashMap<&'static str, f64>>> {
    let (ids, lo) = sample;
    let expected = ids.len();
    let mut measured = HashMap::new();
    let ids_where = WhereText::new(format!(
        "id IN ({})",
        ids.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")
    ));
    let range_where = WhereText::new(format!(
        "id > {lo} AND id <= {}",
        lo + expected as i64
    ));
    let name_where = WhereText::new(format!(
        "first_name IN ({})",
        ids.iter().map(|id| format!("'First{id}'")).collect::<Vec<_>>().join(",")
    ));
    for (shape, where_clause) in [
        ("ids", &ids_where),
        ("where", &range_where),
        ("firstName", &name_where),
    ] {
        let default_ms = time(|| async {
            check_enriched(&contacts_repo.read_where(where_clause, None).try_collect::<Vec<_>>().await?, expected, related, check)
        })
        .await?;
        let hashset_ms = time(|| async {
            check_enriched(&hashset_repo.read_where(where_clause, None).try_collect::<Vec<_>>().await?, expected, related, check)
        })
        .await?;
        let fields = [
            "Contact.id",
            "Contact.firstName",
            "Address.id",
            "Phone.id",
            "ContactSettings.key",
            "ContactSettings.value",
        ];
        let aliases = [
            Some("id"),
            Some("firstName"),
            Some("addressId"),
            Some("phoneId"),
            Some("settingKey"),
            Some("settingValue"),
        ];
        let joins = [
            Join::left("Address", "Contact.id", "Address.contactId"),
            Join::left("Phone", "Contact.id", "Phone.contactId"),
            Join::left("ContactSettings", "Contact.id", "ContactSettings.contactId"),
        ];
        let join_where = match shape {
            "ids" => WhereText::new(format!(
                "contacts.id IN ({})",
                ids.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")
            )),
            "where" => WhereText::new(format!(
                "contacts.id > {lo} AND contacts.id <= {}",
                lo + expected as i64
            )),
            _ => WhereText::new(format!(
                "contacts.first_name IN ({})",
                ids.iter().map(|id| format!("'First{id}'")).collect::<Vec<_>>().join(",")
            )),
        };
        let mut options = SelectStatementOptions::new("Contact", &fields);
        options.aliases = &aliases;
        options.joins = &joins;
        options.where_clause = Some(&join_where);
        let select = SelectStatement::new(options);
        let flat_ms = time(|| async {
            check_mapped(
                &mapper.map(join_repo.read(Some(&select), None).try_collect::<Vec<_>>().await?),
                expected,
                related,
                check,
            )
        })
        .await?;
        measured.insert(
            shape,
            HashMap::from([("default", default_ms), ("hashset", hashset_ms), ("flat", flat_ms)]),
        );
    }
    let mut by_mode = HashMap::new();
    for mode in ["default", "hashset", "flat"] {
        by_mode.insert(
            mode,
            measured
                .iter()
                .map(|(shape, modes)| (*shape, modes[mode]))
                .collect(),
        );
    }
    Ok(by_mode)
}

fn check_enriched(loaded: &[Row], expected: usize, related: usize, check: bool) -> Result<()> {
    if !check {
        return Ok(());
    }
    if loaded.len() != expected {
        return Err(datasources::DatasourceError::message(format!("read count {}", loaded.len())));
    }
    if loaded.iter().any(|row| encoded_count(row, "addresses") != related || encoded_count(row, "phones") != related || encoded_count(row, "settings") != related)
    {
        return Err(datasources::DatasourceError::message("read related"));
    }
    Ok(())
}

fn check_mapped(loaded: &[datasources::MappedRow], expected: usize, related: usize, check: bool) -> Result<()> {
    if !check {
        return Ok(());
    }
    if loaded.len() != expected {
        return Err(datasources::DatasourceError::message(format!("flat count {}", loaded.len())));
    }
    if loaded.iter().any(|row| many_count(row, "addresses") != related || many_count(row, "phones") != related || many_count(row, "settings") != related)
    {
        return Err(datasources::DatasourceError::message("flat related"));
    }
    Ok(())
}

fn encoded_count(row: &Row, name: &str) -> usize {
    decode_rows(row.get(name)).len()
}

fn many_count(row: &datasources::MappedRow, name: &str) -> usize {
    match row.get(name) {
        Some(MappedValue::Many(items)) => items.len(),
        _ => 0,
    }
}

fn env(name: &str, fallback: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| fallback.into())
}

