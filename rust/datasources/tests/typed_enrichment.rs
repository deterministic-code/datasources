use datasources::*;
use datasources_memory::MemoryDriver;
use futures_util::TryStreamExt;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, Facet)]
#[facet(crate = ::datasources::facet)]
struct Parent {
    id: i64,
    label: String,
    children: Vec<Child>,
}

#[derive(Clone, Debug, Default, PartialEq, Facet)]
#[facet(crate = ::datasources::facet)]
struct Child {
    id: i64,
    parent_id: i64,
    label: String,
    line2: Option<String>,
    created: Option<chrono::DateTime<chrono::Utc>>,
}

impl SchemaObject for Parent {
    fn assign_from_row(&mut self, from: &Row, cells: AssignCells<'_>) -> Result<()> {
        self.id = assign_i64(from, "id", cells)?;
        self.label = assign_string(from, "label", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> Row {
        let mut row = Row::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("label".into(), Value::from(self.label.clone()));
        row
    }

    fn nested_payload(&self, name: &str) -> Vec<Row> {
        match name {
            "children" => self.children.iter().map(|item| item.row_with_payloads()).collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<Row>) -> Result<()> {
        match name {
            "children" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = Child::default();
                    item.assign_from_row(&row, &assigned)?;
                    items.push(item);
                }
                self.children = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &Row) -> Result<()> {
        if let Some(cell) = row.get("children") {
            self.apply_nested("children", decode_rows(Some(cell)))?;
        }
        Ok(())
    }
}

impl SchemaObject for Child {
    fn assign_from_row(&mut self, from: &Row, cells: AssignCells<'_>) -> Result<()> {
        self.id = assign_i64(from, "id", cells)?;
        self.parent_id = assign_i64(from, "parent_id", cells)?;
        self.label = assign_string(from, "label", cells)?;
        self.line2 = assign_string_opt(from, "line2", cells)?;
        self.created = assign_datetime_opt(from, "created", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> Row {
        let mut row = Row::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("parent_id".into(), Value::from(self.parent_id));
        row.insert("label".into(), Value::from(self.label.clone()));
        row.insert("line2".into(), Value::from(self.line2.clone()));
        row.insert("created".into(), Value::from(self.created));
        row
    }
}

fn parent_options() -> CRUDRepositoryOptions {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Parent".into();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "label".into()];
    options.create_properties = Some(vec!["label".into()]);
    options.schema = Schema::new(std::collections::HashMap::from([
        ("id".into(), SchemaColumn {
            type_name: "integer".into(),
            nullable: false,
            has_default: true,
            is_id: true,
        }),
        ("label".into(), SchemaColumn {
            type_name: "string".into(),
            nullable: false,
            has_default: false,
            is_id: false,
        }),
    ]));
    options
}

fn child_options() -> CRUDRepositoryOptions {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Child".into();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "parent_id".into(), "label".into(), "line2".into(), "created".into()];
    options.create_properties = Some(vec!["parent_id".into(), "label".into(), "line2".into(), "created".into()]);
    options
}

fn child_repo(connection: Arc<dyn Connection>) -> Arc<CRUDRepository> {
    Arc::new(CRUDRepository::<Row>::new(connection, child_options()).unwrap())
}

fn child_typed_repo(connection: Arc<dyn Connection>) -> Arc<CRUDRepository<Child>> {
    Arc::new(CRUDRepository::<Child>::new(connection, child_options()).unwrap())
}

#[test]
fn typed_parent_payload_reads_children() {
    let parent = Parent {
        label: "p".into(),
        children: vec![Child {
            label: "a".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let rows = parent.payload("children");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("label"), Some(&Value::from("a")));
    let mut empty = Parent::default();
    empty.set_payload("children", rows).unwrap();
    assert_eq!(empty.children[0].label, "a");
}

#[tokio::test]
async fn typed_create_persists_and_reads_list_children() {
    let connection = MemoryDriver.connection(None);
    connection.open().await.unwrap();
    let mut parents = CRUDRepository::<Parent>::new(Arc::clone(&connection), parent_options()).unwrap();
    let children = child_repo(connection);
    parents.add_enriched(
        Enrichment::new(
            "children",
            "id",
            "parent_id",
            None,
            EnrichmentPropertyType::List,
        ),
        children.clone(),
        None,
    );
    let stamp = chrono::DateTime::parse_from_rfc3339("2024-06-01T12:00:00Z")
        .unwrap()
        .with_timezone(&chrono::Utc);
    let created = parents
        .create(Parent {
            label: "p".into(),
            children: vec![Child {
                label: "a".into(),
                line2: Some("Room 12".into()),
                created: Some(stamp),
                ..Default::default()
            }],
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(created.id > 0);
    assert_eq!(created.children.len(), 1);
    assert_eq!(created.children[0].label, "a");
    assert_eq!(created.children[0].parent_id, created.id);
    assert_eq!(created.children[0].line2.as_deref(), Some("Room 12"));
    assert_eq!(created.children[0].created, Some(stamp));
    let read = parents.read(None, None).try_collect::<Vec<_>>().await.unwrap();
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].children[0].label, "a");
    assert_eq!(read[0].children[0].line2.as_deref(), Some("Room 12"));
    assert_eq!(read[0].children[0].created, Some(stamp));
}

#[tokio::test]
async fn typed_create_persists_list_children_on_typed_repo() {
    let connection = MemoryDriver.connection(None);
    connection.open().await.unwrap();
    let mut parents = CRUDRepository::<Parent>::new(Arc::clone(&connection), parent_options()).unwrap();
    let children = child_typed_repo(connection);
    parents.add_enriched(
        Enrichment::new(
            "children",
            "id",
            "parent_id",
            None,
            EnrichmentPropertyType::List,
        ),
        children.clone(),
        None,
    );
    let stamp = chrono::DateTime::parse_from_rfc3339("2024-06-01T12:00:00Z")
        .unwrap()
        .with_timezone(&chrono::Utc);
    let created = parents
        .create(Parent {
            label: "p".into(),
            children: vec![Child {
                label: "a".into(),
                line2: Some("Room 12".into()),
                created: Some(stamp),
                ..Default::default()
            }],
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(created.id > 0);
    assert_eq!(created.children.len(), 1);
    assert_eq!(created.children[0].line2.as_deref(), Some("Room 12"));
    assert_eq!(created.children[0].parent_id, created.id);
    let read = parents.read(None, None).try_collect::<Vec<_>>().await.unwrap();
    assert_eq!(read[0].children[0].line2.as_deref(), Some("Room 12"));
    assert_eq!(read[0].children[0].created, Some(stamp));
}

#[derive(Clone, Debug, Default, PartialEq, Facet)]
#[facet(crate = ::datasources::facet)]
struct Person {
    id: i64,
    gender_type_name: String,
}

impl SchemaObject for Person {
    fn assign_from_row(&mut self, from: &Row, cells: AssignCells<'_>) -> Result<()> {
        self.id = assign_i64(from, "id", cells)?;
        self.gender_type_name = assign_string(from, "gender_type_name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> Row {
        let mut row = Row::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("gender_type_name".into(), Value::from(self.gender_type_name.clone()));
        row
    }
}

fn person_options() -> CRUDRepositoryOptions {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Person".into();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "gender_type_id".into()];
    options.create_properties = Some(vec!["gender_type_id".into()]);
    options.schema = Schema::new(std::collections::HashMap::from([
        ("id".into(), SchemaColumn {
            type_name: "integer".into(),
            nullable: false,
            has_default: true,
            is_id: true,
        }),
        ("gender_type_id".into(), SchemaColumn {
            type_name: "integer".into(),
            nullable: false,
            has_default: false,
            is_id: false,
        }),
    ]));
    options
}

#[derive(Clone, Debug, Default, PartialEq, Facet)]
#[facet(crate = ::datasources::facet)]
struct Gender {
    id: i64,
    name: String,
}

impl SchemaObject for Gender {
    fn assign_from_row(&mut self, from: &Row, cells: AssignCells<'_>) -> Result<()> {
        self.id = assign_i64(from, "id", cells)?;
        self.name = assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> Row {
        let mut row = Row::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("name".into(), Value::from(self.name.clone()));
        row
    }
}

fn gender_options() -> CRUDRepositoryOptions {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Gender".into();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "name".into()];
    options.create_properties = Some(vec!["name".into()]);
    options
}

fn gender_repo(connection: Arc<dyn Connection>) -> Arc<CRUDRepository> {
    Arc::new(CRUDRepository::<Row>::new(connection, gender_options()).unwrap())
}

fn gender_typed_repo(connection: Arc<dyn Connection>) -> Arc<CRUDRepository<Gender>> {
    Arc::new(CRUDRepository::<Gender>::new(connection, gender_options()).unwrap())
}

#[tokio::test]
async fn typed_create_resolves_lookup_name_without_source_property() {
    let connection = MemoryDriver.connection(None);
    connection.open().await.unwrap();
    let genders = gender_repo(Arc::clone(&connection));
    let mut female = Row::new();
    female.insert("name".into(), Value::from("Female"));
    let female = genders.create(female).await.unwrap();
    let mut people = CRUDRepository::<Person>::new(connection, person_options()).unwrap();
    people.add_enriched(
        Enrichment::new(
            "gender_type_name",
            "gender_type_id",
            "id",
            Some("name".into()),
            EnrichmentPropertyType::Object,
        ),
        genders.clone(),
        None,
    );
    let created = people
        .create(Person {
            gender_type_name: "Female".into(),
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(created.id > 0);
    assert_eq!(created.gender_type_name, "Female");
    assert_eq!(female.get("name"), Some(&Value::from("Female")));
    let read = people.read(None, None).try_collect::<Vec<_>>().await.unwrap();
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].gender_type_name, "Female");
    let unknown = people
        .create(Person {
            gender_type_name: "Nope".into(),
            ..Default::default()
        })
        .await
        .err()
        .unwrap();
    assert!(unknown.to_string().contains("Unknown gender_type_name"));
}

#[tokio::test]
async fn typed_create_resolves_lookup_on_typed_gender_repo() {
    let connection = MemoryDriver.connection(None);
    connection.open().await.unwrap();
    let genders = gender_typed_repo(Arc::clone(&connection));
    let female = genders
        .create(Gender {
            name: "Female".into(),
            ..Default::default()
        })
        .await
        .unwrap();
    let mut people = CRUDRepository::<Person>::new(connection, person_options()).unwrap();
    people.add_enriched(
        Enrichment::new(
            "gender_type_name",
            "gender_type_id",
            "id",
            Some("name".into()),
            EnrichmentPropertyType::Object,
        ),
        genders.clone(),
        None,
    );
    let created = people
        .create(Person {
            gender_type_name: "Female".into(),
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(created.id > 0);
    assert_eq!(created.gender_type_name, "Female");
    assert_eq!(female.name, "Female");
    let read = people.read(None, None).try_collect::<Vec<_>>().await.unwrap();
    assert_eq!(read[0].gender_type_name, "Female");
}

#[derive(Clone, Debug, Default, PartialEq, Facet)]
#[facet(crate = ::datasources::facet)]
struct AddressView {
    id: i64,
    contact_id: i64,
    line: String,
}

#[derive(Clone, Debug, Default, PartialEq, Facet)]
#[facet(crate = ::datasources::facet)]
struct ContactView {
    id: i64,
    addresses: Vec<AddressView>,
}

impl SchemaObject for AddressView {
    fn assign_from_row(&mut self, from: &Row, cells: AssignCells<'_>) -> Result<()> {
        self.id = assign_i64(from, "id", cells)?;
        self.contact_id = assign_i64(from, "contact_id", cells)?;
        self.line = assign_string(from, "line", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> Row {
        let mut row = Row::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("contact_id".into(), Value::from(self.contact_id));
        row.insert("line".into(), Value::from(self.line.clone()));
        row
    }
}

impl SchemaObject for ContactView {
    fn assign_from_row(&mut self, from: &Row, cells: AssignCells<'_>) -> Result<()> {
        self.id = assign_i64(from, "id", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> Row {
        let mut row = Row::new();
        row.insert("id".into(), Value::from(self.id));
        row
    }

    fn nested_payload(&self, name: &str) -> Vec<Row> {
        match name {
            "addresses" => self.addresses.iter().map(|item| item.row_with_payloads()).collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<Row>) -> Result<()> {
        match name {
            "addresses" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = AddressView::default();
                    item.assign_from_row(&row, &assigned)?;
                    items.push(item);
                }
                self.addresses = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &Row) -> Result<()> {
        if let Some(cell) = row.get("addresses") {
            self.apply_nested("addresses", decode_rows(Some(cell)))?;
        }
        Ok(())
    }
}

#[tokio::test]
async fn typed_list_stamps_integer_contact_id() {
    let connection = MemoryDriver.connection(None);
    connection.open().await.unwrap();
    let mut contacts = CRUDRepository::<ContactView>::new(Arc::clone(&connection), {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Contact".into();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into()];
        options.create_properties = Some(vec![]);
        options.schema = Schema::new(std::collections::HashMap::from([(
            "id".into(),
            SchemaColumn {
                type_name: "integer".into(),
                nullable: false,
                has_default: true,
                is_id: true,
            },
        )]));
        options
    })
    .unwrap();
    let addresses = CRUDRepository::<AddressView>::new(connection, {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Address".into();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "contact_id".into(), "line".into()];
        options.create_properties = Some(vec!["contact_id".into(), "line".into()]);
        options.schema = Schema::new(std::collections::HashMap::from([
            (
                "id".into(),
                SchemaColumn {
                    type_name: "integer".into(),
                    nullable: false,
                    has_default: true,
                    is_id: true,
                },
            ),
            (
                "contact_id".into(),
                SchemaColumn {
                    type_name: "integer".into(),
                    nullable: false,
                    has_default: false,
                    is_id: false,
                },
            ),
            (
                "line".into(),
                SchemaColumn {
                    type_name: "string".into(),
                    nullable: false,
                    has_default: false,
                    is_id: false,
                },
            ),
        ]));
        options
    })
    .unwrap();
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
    let created = contacts
        .create(ContactView {
            addresses: vec![AddressView {
                line: "1 Main".into(),
                ..Default::default()
            }],
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(created.id > 0);
    let read = contacts.read(None, None).try_collect::<Vec<_>>().await.unwrap();
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].addresses[0].contact_id, created.id);
    assert_eq!(read[0].addresses[0].line, "1 Main");
}
