use crate::command::SqliteCommand;
use crate::connection::SqliteConnection;
use datasources::{
    Command, Connection, CRUDRepository, CRUDRepositoryOptions, Enrichment, EnrichmentPropertyType,
    Native, Schema, SchemaColumn, SchemaObject, Value,
};
use futures_util::TryStreamExt;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, datasources::Facet)]
#[facet(crate = ::datasources::facet)]
struct AddressType {
    id: i64,
    name: String,
}

#[derive(Clone, Debug, PartialEq, datasources::Facet)]
#[facet(crate = ::datasources::facet)]
struct AddressView {
    id: i64,
    contact_id: i64,
    line1: String,
    line2: Option<String>,
    latitude: Option<i32>,
    address_type_name: String,
}

impl Default for AddressView {
    fn default() -> Self {
        Self {
            id: 0,
            contact_id: 0,
            line1: String::new(),
            line2: None,
            latitude: None,
            address_type_name: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, datasources::Facet)]
#[facet(crate = ::datasources::facet)]
struct LocalePref {
    locale: String,
    timezone: String,
}

#[derive(Clone, Debug, Default, PartialEq, datasources::Facet)]
#[facet(crate = ::datasources::facet)]
struct PrefRow {
    id: i64,
    contact_id: i64,
    name: String,
    locale: String,
    timezone: String,
}

#[derive(Clone, Debug, Default, PartialEq, datasources::Facet)]
#[facet(crate = ::datasources::facet)]
struct ContactView {
    id: i64,
    name: String,
    addresses: Vec<AddressView>,
    prefs: HashMap<String, LocalePref>,
}

impl SchemaObject for AddressType {
    fn assign_from_row(&mut self, from: &datasources::Row, cells: datasources::AssignCells<'_>) -> datasources::Result<()> {
        self.id = datasources::assign_i64(from, "id", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("name".into(), Value::from(self.name.clone()));
        row
    }
}

impl SchemaObject for AddressView {
    fn assign_from_row(&mut self, from: &datasources::Row, cells: datasources::AssignCells<'_>) -> datasources::Result<()> {
        self.id = datasources::assign_i64(from, "id", cells)?;
        self.contact_id = datasources::assign_i64(from, "contact_id", cells)?;
        self.line1 = datasources::assign_string(from, "line1", cells)?;
        self.line2 = datasources::assign_string_opt(from, "line2", cells)?;
        self.latitude = datasources::assign_i32_opt(from, "latitude", cells)?;
        self.address_type_name = datasources::assign_string(from, "address_type_name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("contact_id".into(), Value::from(self.contact_id));
        row.insert("line1".into(), Value::from(self.line1.clone()));
        row.insert("line2".into(), Value::from(self.line2.clone()));
        row.insert("latitude".into(), Value::from(self.latitude));
        row.insert("address_type_name".into(), Value::from(self.address_type_name.clone()));
        row
    }
}

impl SchemaObject for LocalePref {
    fn assign_from_row(&mut self, from: &datasources::Row, cells: datasources::AssignCells<'_>) -> datasources::Result<()> {
        self.locale = datasources::assign_string(from, "locale", cells)?;
        self.timezone = datasources::assign_string(from, "timezone", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("locale".into(), Value::from(self.locale.clone()));
        row.insert("timezone".into(), Value::from(self.timezone.clone()));
        row
    }
}

impl SchemaObject for PrefRow {
    fn assign_from_row(&mut self, from: &datasources::Row, cells: datasources::AssignCells<'_>) -> datasources::Result<()> {
        self.id = datasources::assign_i64(from, "id", cells)?;
        self.contact_id = datasources::assign_i64(from, "contact_id", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        self.locale = datasources::assign_string(from, "locale", cells)?;
        self.timezone = datasources::assign_string(from, "timezone", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("contact_id".into(), Value::from(self.contact_id));
        row.insert("name".into(), Value::from(self.name.clone()));
        row.insert("locale".into(), Value::from(self.locale.clone()));
        row.insert("timezone".into(), Value::from(self.timezone.clone()));
        row
    }
}

impl SchemaObject for ContactView {
    fn assign_from_row(&mut self, from: &datasources::Row, cells: datasources::AssignCells<'_>) -> datasources::Result<()> {
        self.id = datasources::assign_i64(from, "id", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("name".into(), Value::from(self.name.clone()));
        row
    }

    fn nested_payload(&self, name: &str) -> Vec<datasources::Row> {
        match name {
            "addresses" => self.addresses.iter().map(|item| item.row_with_payloads()).collect(),
            "prefs" => self
                .prefs
                .iter()
                .map(|(key, value)| {
                    let mut row = value.row_with_payloads();
                    row.insert("key".into(), Value::from(key.clone()));
                    row
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<datasources::Row>) -> datasources::Result<()> {
        match name {
            "addresses" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = AddressView::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    items.push(item);
                }
                self.addresses = items;
                Ok(())
            }
            "prefs" => {
                let mut items = HashMap::new();
                for row in rows {
                    let key = row
                        .get("key")
                        .or_else(|| row.get("Key"))
                        .map(Value::wire_text)
                        .unwrap_or_default();
                    let mut item = LocalePref::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    items.insert(key, item);
                }
                self.prefs = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &datasources::Row) -> datasources::Result<()> {
        for name in ["addresses", "prefs"] {
            if let Some(cell) = row.get(name) {
                self.apply_nested(name, datasources::decode_rows(Some(cell)))?;
            }
        }
        Ok(())
    }
}

fn column(type_name: &str, nullable: bool, has_default: bool, is_id: bool) -> SchemaColumn {
    SchemaColumn {
        type_name: type_name.into(),
        nullable,
        has_default,
        is_id,
    }
}

async fn open() -> Arc<SqliteConnection> {
    let conn = Arc::new(SqliteConnection::new(Some(":memory:".into())));
    conn.open().await.unwrap();
    let command = SqliteCommand::new(Arc::clone(&conn));
    for sql in [
        "CREATE TABLE contacts (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL)",
        "CREATE TABLE address_types (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL)",
        "CREATE TABLE addresses (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            contact_id INTEGER NOT NULL,
            address_type_id INTEGER NOT NULL,
            line1 TEXT NOT NULL,
            line2 TEXT,
            latitude INTEGER
        )",
        "CREATE TABLE prefs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            contact_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            locale TEXT NOT NULL,
            timezone TEXT NOT NULL
        )",
        "INSERT INTO address_types (name) VALUES ('Home')",
        "INSERT INTO address_types (name) VALUES ('Work')",
    ] {
        command.execute_native(&Native::new(sql), None).await.unwrap();
    }
    conn
}

fn contact_repo(connection: Arc<dyn Connection>) -> CRUDRepository<ContactView> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "contacts".into();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "name".into()];
    options.create_properties = Some(vec!["name".into()]);
    options.update_properties = Some(vec!["name".into()]);
    options.schema = Schema::new(HashMap::from([
        ("id".into(), column("integer", false, true, true)),
        ("name".into(), column("string", false, false, false)),
    ]));
    CRUDRepository::<ContactView>::new(connection, options).unwrap()
}

fn address_repo(connection: Arc<dyn Connection>) -> CRUDRepository<AddressView> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "addresses".into();
    options.ids = vec!["id".into()];
    options.read_properties = vec![
        "id".into(),
        "contact_id".into(),
        "address_type_id".into(),
        "line1".into(),
        "line2".into(),
        "latitude".into(),
    ];
    options.create_properties = Some(vec![
        "contact_id".into(),
        "address_type_id".into(),
        "line1".into(),
        "line2".into(),
        "latitude".into(),
    ]);
    options.update_properties = Some(vec![
        "contact_id".into(),
        "address_type_id".into(),
        "line1".into(),
        "line2".into(),
        "latitude".into(),
    ]);
    options.schema = Schema::new(HashMap::from([
        ("id".into(), column("integer", false, true, true)),
        ("contact_id".into(), column("integer", false, false, false)),
        ("address_type_id".into(), column("integer", false, false, false)),
        ("line1".into(), column("string", false, false, false)),
        ("line2".into(), column("string", true, false, false)),
        ("latitude".into(), column("integer", true, false, false)),
    ]));
    CRUDRepository::<AddressView>::new(connection, options).unwrap()
}

fn type_repo(connection: Arc<dyn Connection>) -> CRUDRepository<AddressType> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "address_types".into();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "name".into()];
    options.create_properties = Some(vec!["name".into()]);
    options.schema = Schema::new(HashMap::from([
        ("id".into(), column("integer", false, true, true)),
        ("name".into(), column("string", false, false, false)),
    ]));
    CRUDRepository::<AddressType>::new(connection, options).unwrap()
}

fn pref_repo(connection: Arc<dyn Connection>) -> CRUDRepository<PrefRow> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "prefs".into();
    options.ids = vec!["id".into()];
    options.read_properties = vec![
        "id".into(),
        "contact_id".into(),
        "name".into(),
        "locale".into(),
        "timezone".into(),
    ];
    options.create_properties = Some(vec![
        "contact_id".into(),
        "name".into(),
        "locale".into(),
        "timezone".into(),
    ]);
    options.update_properties = Some(vec![
        "contact_id".into(),
        "name".into(),
        "locale".into(),
        "timezone".into(),
    ]);
    options.schema = Schema::new(HashMap::from([
        ("id".into(), column("integer", false, true, true)),
        ("contact_id".into(), column("integer", false, false, false)),
        ("name".into(), column("string", false, false, false)),
        ("locale".into(), column("string", false, false, false)),
        ("timezone".into(), column("string", false, false, false)),
    ]));
    CRUDRepository::<PrefRow>::new(connection, options).unwrap()
}

fn wired(connection: Arc<SqliteConnection>) -> CRUDRepository<ContactView> {
    let types = Arc::new(type_repo(connection.clone()));
    let mut addresses = address_repo(connection.clone());
    addresses.add_enriched(
        Enrichment::new(
            "address_type_name",
            "address_type_id",
            "id",
            Some("name".into()),
            EnrichmentPropertyType::Object,
        ),
        types,
        None,
    );
    let prefs = Arc::new(pref_repo(connection.clone()));
    let mut contacts = contact_repo(connection);
    contacts.add_enriched(
        Enrichment::new(
            "addresses",
            "id",
            "contact_id",
            None,
            EnrichmentPropertyType::List,
        ),
        Arc::new(addresses),
        None,
    );
    contacts.add_enriched(
        Enrichment::new(
            "prefs",
            "id",
            "contact_id",
            None,
            EnrichmentPropertyType::Dictionary,
        )
        .with_dictionary_key("name"),
        prefs,
        None,
    );
    contacts
}

fn ada() -> ContactView {
    ContactView {
        name: "Ada".into(),
        addresses: vec![AddressView {
            address_type_name: "Home".into(),
            line1: "12 Analytical Engine".into(),
            line2: Some("Room 12".into()),
            ..AddressView::default()
        }],
        prefs: HashMap::from([(
            "home".into(),
            LocalePref {
                locale: "en-GB".into(),
                timezone: "Europe/London".into(),
            },
        )]),
        ..ContactView::default()
    }
}

#[tokio::test]
async fn create_rereads_typed_list_option_and_dictionary() {
    let conn = open().await;
    let contacts = wired(conn);
    let created = contacts.create(ada()).await.unwrap();
    assert!(created.id > 0);
    assert_eq!(created.addresses.len(), 1);
    assert_eq!(created.addresses[0].line1, "12 Analytical Engine");
    assert_eq!(created.addresses[0].line2.as_deref(), Some("Room 12"));
    assert_eq!(created.addresses[0].address_type_name, "Home");
    assert!(created.addresses[0].latitude.is_none());
    assert_eq!(
        created.prefs.get("home").map(|pref| pref.locale.as_str()),
        Some("en-GB")
    );
    let read = contacts.read(None, None).try_collect::<Vec<_>>().await.unwrap();
    assert_eq!(read[0].addresses[0].line2.as_deref(), Some("Room 12"));
    assert_eq!(read[0].prefs["home"].timezone, "Europe/London");
}

#[tokio::test]
async fn update_stamp_keeps_typed_list_line2() {
    let conn = open().await;
    let contacts = wired(conn);
    let mut created = contacts.create(ada()).await.unwrap();
    created.addresses[0].line1 = "12 Engine".into();
    contacts.update(created.clone(), None).await.unwrap();
    let read = contacts
        .read_single_by_id(&Value::Int(created.id))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(read.addresses[0].line1, "12 Engine");
    assert_eq!(read.addresses[0].line2.as_deref(), Some("Room 12"));
    assert_eq!(read.addresses[0].address_type_name, "Home");
}
