use crate::array_reader::ArrayReader;
use crate::command::Command;
use crate::command_middleware::CommandMiddleware;
use crate::command_middleware_host::CommandMiddlewareHost;
use crate::connection::Connection;
use crate::decode_rows;
use crate::encode_rows;
use crate::mappers::{
    DictionaryMapper, FlatToNestedMapper, MappedRow, MappedValue, Mapper, TypeMap, TypeMapField,
    TypeMapGroup,
};
use crate::mocks::MockConnection;
use crate::native::Native;
use crate::parameter::Parameter;
use crate::reader::Reader;
use crate::readonly_enrichment_strategy::ReadonlyEnrichmentStrategy;
use crate::readonly_repository::ReadonlyRepository;
use crate::readonly_repository_mapping_options::ReadonlyRepositoryMappingOptions;
use crate::converters::SchemaObject;
use crate::crud_repository::CRUDRepository;
use crate::crud_repository_options::CRUDRepositoryOptions;
use crate::repository::IReadonlyRepository;
use crate::schema_of::SchemaOf;
use crate::response::Response;
use crate::result::Result;
use crate::row::Row;
use crate::schema::{Schema, SchemaColumn};
use crate::value::Value;
use crate::{Enrichment, EnrichmentPropertyType, FlatToNestedEnrichmentStrategy};
use async_trait::async_trait;
use facet::Facet;
use futures_util::TryStreamExt;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

struct QueueCommand {
    connection: Arc<dyn Connection>,
    host: CommandMiddlewareHost,
    texts: Mutex<Vec<String>>,
    batches: Mutex<VecDeque<Vec<Row>>>,
}

impl QueueCommand {
    fn new(batches: Vec<Vec<Row>>) -> Arc<Self> {
        Arc::new(Self {
            connection: Arc::new(crate::stubs::StubConnection::new("mock")),
            host: CommandMiddlewareHost::new(),
            texts: Mutex::new(Vec::new()),
            batches: Mutex::new(VecDeque::from(batches)),
        })
    }
}

#[async_trait]
impl Command for QueueCommand {
    fn connection(&self) -> Arc<dyn Connection> {
        Arc::clone(&self.connection)
    }

    fn add_middleware(&self, middleware: Arc<dyn CommandMiddleware>) {
        self.host.add_middleware(middleware);
    }

    fn schema(&self) -> Option<Schema> {
        self.host.schema()
    }

    fn set_schema(&self, schema: Option<Schema>) {
        self.host.set_schema(schema);
    }

    async fn execute_reader_native(
        &self,
        text: &Native,
        parameters: Option<&[Parameter]>,
    ) -> Result<Box<dyn Reader>> {
        self.host
            .run(text.text(), parameters, |query, _params| async {
                self.texts.lock().expect("texts").push(query);
                let rows = self
                    .batches
                    .lock()
                    .expect("batches")
                    .pop_front()
                    .unwrap_or_default();
                Ok((
                    Box::new(ArrayReader::new(rows.clone())) as Box<dyn Reader>,
                    rows,
                ))
            })
            .await
    }

    async fn execute_native(
        &self,
        text: &Native,
        parameters: Option<&[Parameter]>,
    ) -> Result<Response> {
        self.host
            .run(text.text(), parameters, |_query, _params| async {
                Ok((Response::new(Value::Null, 0, None), vec![]))
            })
            .await
    }
}

fn record(pairs: &[(&str, Value)]) -> Row {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), value.clone()))
        .collect()
}

fn parent_options() -> ReadonlyRepositoryMappingOptions {
    let mut options = ReadonlyRepositoryMappingOptions::default();
    options.entity = "Parent".into();
    options.read_properties = vec!["Id".into()];
    options.schema = Schema {
        type_name: "Parent".into(),
        columns: HashMap::from([("Id".into(), SchemaColumn::new("integer"))]),
    };
    options
}

fn parent_join_options() -> ReadonlyRepositoryMappingOptions {
    let mut options = parent_options();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("Parent".to_string(), "parents".to_string()),
        ("Child".to_string(), "children".to_string()),
    ])));
    options
}

fn child_options() -> ReadonlyRepositoryMappingOptions {
    let mut options = ReadonlyRepositoryMappingOptions::default();
    options.entity = "Child".into();
    options.read_properties = vec!["Id".into(), "ParentId".into(), "Label".into()];
    options.schema = Schema {
        type_name: "Child".into(),
        columns: HashMap::from([
            (
                "Id".into(),
                SchemaColumn {
                    is_id: true,
                    ..SchemaColumn::new("integer")
                },
            ),
            ("ParentId".into(), SchemaColumn::new("integer")),
            ("Label".into(), SchemaColumn::new("string")),
        ]),
    };
    options
}

fn join_rows() -> Vec<Row> {
    vec![
        record(&[
            ("Id", Value::Int(1)),
            ("ChildId", Value::Int(10)),
            ("ParentId", Value::Int(1)),
            ("Label", Value::from("a")),
        ]),
        record(&[
            ("Id", Value::Int(1)),
            ("ChildId", Value::Int(11)),
            ("ParentId", Value::Int(1)),
            ("Label", Value::from("b")),
        ]),
    ]
}

fn labels(item: &Row) -> Vec<String> {
    decode_rows(item.get("Children"))
        .into_iter()
        .filter_map(|child| match child.get("Label") {
            Some(Value::Text(text)) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

struct NestedParentMapper(FlatToNestedMapper);

impl Mapper<Vec<Row>, Vec<Row>> for NestedParentMapper {
    fn map(&self, rows: Vec<Row>) -> Vec<Row> {
        Mapper::map(&self.0, rows)
            .into_iter()
            .map(row_of)
            .collect()
    }

    fn reverse_map(&self, _value: Vec<Row>) -> Vec<Row> {
        panic!("reverse")
    }
}

fn row_of(mapped: MappedRow) -> Row {
    mapped
        .into_iter()
        .map(|(key, value)| (key, value_of(value)))
        .collect()
}

fn value_of(value: MappedValue) -> Value {
    match value {
        MappedValue::Cell(cell) => cell,
        MappedValue::Many(items) => encode_rows(&items.into_iter().map(row_of).collect::<Vec<_>>()),
        MappedValue::Map(items) => encode_rows(
            &items
                .into_iter()
                .map(|(key, value)| {
                    Row::from([
                        ("key".to_string(), Value::from(key)),
                        ("value".to_string(), value),
                    ])
                })
                .collect::<Vec<_>>(),
        ),
    }
}

fn nested_map() -> TypeMap {
    TypeMap::new(
        "Id",
        vec![
            ("Id".into(), TypeMapField::column("Id")),
            (
                "Children".into(),
                TypeMapField::Group(TypeMapGroup::new(
                    "ChildId",
                    vec![
                        ("Id".into(), TypeMapField::column("ChildId")),
                        ("Label".into(), TypeMapField::column("Label")),
                    ],
                )),
            ),
        ],
    )
}

#[tokio::test]
async fn fills_lists_and_read_single_is_enriched() {
    let command = QueueCommand::new(vec![vec![record(&[("Id", Value::Int(1))])], join_rows()]);
    let connection = MockConnection::with_command(command.clone());
    let mut parents_repo = ReadonlyRepository::<Row>::new(connection.clone(), parent_options()).unwrap();
    let children_repo = Arc::new(ReadonlyRepository::<Row>::new(connection.clone(), child_options()).unwrap());
    let join_parent = Arc::new(ReadonlyRepository::<Row>::new(connection, parent_options()).unwrap());
    parents_repo.add_enriched(
        Enrichment::new(
            "Children",
            "Id",
            "ParentId",
            None,
            EnrichmentPropertyType::List,
        ),
        children_repo,
        Some(Arc::new(FlatToNestedEnrichmentStrategy::new(join_parent))),
    );
    let item = IReadonlyRepository::read_single(&parents_repo, None, None)
        .await
        .unwrap()
        .expect("parent");
    assert_eq!(labels(&item), ["a", "b"]);
    let texts = command.texts.lock().expect("texts").clone();
    assert!(texts[1].to_uppercase().contains("JOIN"));
    assert!(texts[1].contains("Parent"));
}

#[tokio::test]
async fn join_uses_related_entity_mapper_on_the_parent() {
    let command = QueueCommand::new(vec![vec![record(&[("Id", Value::Int(1))])], join_rows()]);
    let connection = MockConnection::with_command(command.clone());
    let mut parents_repo =
        ReadonlyRepository::<Row>::new(connection.clone(), parent_join_options()).unwrap();
    let children_repo =
        Arc::new(ReadonlyRepository::<Row>::new(connection.clone(), child_options()).unwrap());
    let join_parent =
        Arc::new(ReadonlyRepository::<Row>::new(connection, parent_join_options()).unwrap());
    parents_repo.add_enriched(
        Enrichment::new(
            "Children",
            "Id",
            "ParentId",
            None,
            EnrichmentPropertyType::List,
        ),
        children_repo,
        Some(Arc::new(FlatToNestedEnrichmentStrategy::new(join_parent))),
    );
    IReadonlyRepository::read_single(&parents_repo, None, None)
        .await
        .unwrap()
        .expect("parent");
    let texts = command.texts.lock().expect("texts").clone();
    assert!(texts[1].contains("parents"));
    assert!(texts[1].contains("children"));
}

#[tokio::test]
async fn fills_lists_with_injected_mapper() {
    let command = QueueCommand::new(vec![vec![record(&[("Id", Value::Int(1))])], join_rows()]);
    let connection = MockConnection::with_command(command);
    let mut parents_repo = ReadonlyRepository::<Row>::new(connection.clone(), parent_options()).unwrap();
    let children_repo = Arc::new(ReadonlyRepository::<Row>::new(connection.clone(), child_options()).unwrap());
    let join_parent = Arc::new(ReadonlyRepository::<Row>::new(connection, parent_options()).unwrap());
    parents_repo.add_enriched(
        Enrichment::new(
            "Children",
            "Id",
            "ParentId",
            None,
            EnrichmentPropertyType::List,
        ),
        children_repo,
        Some(Arc::new(FlatToNestedEnrichmentStrategy::with_mapper(
            join_parent,
            Arc::new(NestedParentMapper(FlatToNestedMapper::new(nested_map()))),
        ))),
    );
    let item = IReadonlyRepository::read_single(&parents_repo, None, None)
        .await
        .unwrap()
        .expect("parent");
    assert_eq!(labels(&item), ["a", "b"]);
}

#[tokio::test]
async fn skips_query_when_parents_have_no_keys() {
    let command = QueueCommand::new(vec![]);
    let connection = MockConnection::with_command(command.clone());
    let parents_repo = Arc::new(ReadonlyRepository::<Row>::new(connection.clone(), parent_options()).unwrap());
    let children_repo = Arc::new(ReadonlyRepository::<Row>::new(connection, child_options()).unwrap());
    let mut parents = Vec::new();
    FlatToNestedEnrichmentStrategy::new(parents_repo)
        .apply(
            children_repo,
            &Enrichment::new(
                "Children",
                "Id",
                "ParentId",
                None,
                EnrichmentPropertyType::List,
            ),
            &mut parents,
            None,
        )
        .await
        .unwrap();
    assert!(command.texts.lock().expect("texts").is_empty());
}

#[derive(Clone, Default, Facet)]
struct Parent {
    id: i64,
}

impl SchemaObject for Parent {
    fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> crate::Result<()> {
        self.id = crate::assign_i64(from, "id", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> Row {
        let mut row = Row::new();
        row.insert("id".into(), Value::from(self.id));
        row
    }
}

#[derive(Clone, Default, Facet)]
struct Child {
    id: i64,
    parent_id: i64,
    kind: i32,
}

impl SchemaObject for Child {
    fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> crate::Result<()> {
        self.id = crate::assign_i64(from, "id", cells)?;
        self.parent_id = crate::assign_i64(from, "parent_id", cells)?;
        self.kind = crate::assign_i32(from, "kind", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> Row {
        let mut row = Row::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("parent_id".into(), Value::from(self.parent_id));
        row.insert("kind".into(), Value::from(self.kind));
        row
    }
}

fn row_options(entity: &str, schema: Schema) -> CRUDRepositoryOptions {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = entity.into();
    options.schema = schema;
    options
}

#[tokio::test]
async fn schema_of_fills_join_columns_and_keeps_each_child() {
    let command = QueueCommand::new(vec![
        vec![record(&[("id", Value::Int(1))])],
        vec![
            record(&[
                ("id", Value::Int(1)),
                ("Childid", Value::Int(10)),
                ("parent_id", Value::Int(1)),
                ("kind", Value::Int(1)),
            ]),
            record(&[
                ("id", Value::Int(1)),
                ("Childid", Value::Int(11)),
                ("parent_id", Value::Int(1)),
                ("kind", Value::Int(2)),
            ]),
        ],
    ]);
    let connection = MockConnection::with_command(command.clone());
    let reflected = CRUDRepository::<Child>::new(connection.clone(), row_options("Child", Schema::default()))
        .unwrap();
    assert!(
        reflected.schema().columns.contains_key("kind"),
        "{:?}",
        reflected.schema().columns.keys().collect::<Vec<_>>()
    );
    let mut parents = CRUDRepository::<Row>::new(
        connection.clone(),
        row_options("Parent", SchemaOf::from::<Parent>()),
    )
    .unwrap();
    let children = Arc::new(
        CRUDRepository::<Row>::new(connection.clone(), row_options("Child", SchemaOf::from::<Child>()))
            .unwrap(),
    );
    let join_parent = Arc::new(
        CRUDRepository::<Row>::new(connection, row_options("Parent", SchemaOf::from::<Parent>())).unwrap(),
    );
    parents.add_enriched(
        Enrichment::new(
            "children",
            "id",
            "parent_id",
            None,
            EnrichmentPropertyType::List,
        ),
        children,
        Some(Arc::new(FlatToNestedEnrichmentStrategy::new(join_parent))),
    );
    let item = IReadonlyRepository::read_single(&parents, None, None)
        .await
        .unwrap()
        .expect("parent");
    let kinds: Vec<_> = decode_rows(item.get("children"))
        .iter()
        .filter_map(|row| match row.get("kind") {
            Some(Value::Int(kind)) => Some(*kind),
            _ => None,
        })
        .collect();
    let sql = command.texts.lock().expect("texts").clone();
    assert_eq!(kinds, [1, 2], "{sql:?}");
    assert!(sql[1].contains("kind"), "{sql:?}");
    assert!(sql[1].contains("Child.id"), "{sql:?}");
}

fn named_schema(entity: &str, columns: &[(&str, bool)]) -> Schema {
    Schema {
        type_name: entity.into(),
        columns: columns
            .iter()
            .map(|(name, is_id)| {
                (
                    (*name).to_string(),
                    SchemaColumn {
                        is_id: *is_id,
                        ..SchemaColumn::new("string")
                    },
                )
            })
            .collect(),
    }
}

fn cells(item: &Row, name: &str, field: &str) -> Vec<Value> {
    decode_rows(item.get(name))
        .into_iter()
        .filter_map(|row| row.get(field).cloned())
        .collect()
}

async fn join_once(
    command: Arc<QueueCommand>,
    parent: CRUDRepositoryOptions,
    child: CRUDRepositoryOptions,
    enrichment: Enrichment,
) -> (Row, Vec<String>) {
    let connection = MockConnection::with_command(command.clone());
    let mut parents = CRUDRepository::<Row>::new(connection.clone(), parent.clone()).unwrap();
    let children = Arc::new(CRUDRepository::<Row>::new(connection.clone(), child).unwrap());
    let join_parent = Arc::new(CRUDRepository::<Row>::new(connection, parent).unwrap());
    parents.add_enriched(
        enrichment,
        children,
        Some(Arc::new(FlatToNestedEnrichmentStrategy::new(join_parent))),
    );
    let item = IReadonlyRepository::read_single(&parents, None, None)
        .await
        .unwrap()
        .expect("parent");
    (item, command.texts.lock().expect("texts").clone())
}

#[tokio::test]
async fn empty_row_schema_selects_only_the_related_key() {
    let command = QueueCommand::new(vec![
        vec![record(&[("id", Value::Int(1))])],
        vec![
            record(&[("id", Value::Int(1)), ("contactId", Value::Int(1))]),
            record(&[("id", Value::Int(1)), ("contactId", Value::Int(1))]),
        ],
    ]);
    let (item, sql) = join_once(
        command,
        row_options("Contact", Schema::default()),
        row_options("Address", Schema::default()),
        Enrichment::new(
            "addresses",
            "id",
            "contactId",
            None,
            EnrichmentPropertyType::List,
        ),
    )
    .await;
    assert_eq!(
        decode_rows(item.get("addresses")).len(),
        1,
        "{sql:?} {:?}",
        item.get("addresses")
    );
    assert!(sql[1].contains("contactId"), "{sql:?}");
    assert!(!sql[1].contains("Address.id"), "{sql:?}");
    assert!(!sql[1].contains("city"), "{sql:?}");
}

#[tokio::test]
async fn row_schema_keeps_each_list_child() {
    let command = QueueCommand::new(vec![
        vec![record(&[("id", Value::Int(1))])],
        vec![
            record(&[
                ("id", Value::Int(1)),
                ("Addressid", Value::Int(10)),
                ("contactId", Value::Int(1)),
                ("city", Value::from("Town")),
            ]),
            record(&[
                ("id", Value::Int(1)),
                ("Addressid", Value::Int(11)),
                ("contactId", Value::Int(1)),
                ("city", Value::from("Other")),
            ]),
        ],
    ]);
    let (item, sql) = join_once(
        command,
        row_options("Contact", named_schema("Contact", &[("id", true)])),
        row_options(
            "Address",
            named_schema("Address", &[("id", true), ("contactId", false), ("city", false)]),
        ),
        Enrichment::new(
            "addresses",
            "id",
            "contactId",
            None,
            EnrichmentPropertyType::List,
        ),
    )
    .await;
    assert_eq!(
        cells(&item, "addresses", "city"),
        [Value::from("Town"), Value::from("Other")],
        "{sql:?}"
    );
    assert!(sql[1].contains("city"), "{sql:?}");
    assert!(sql[1].contains("Address.id"), "{sql:?}");
}

#[tokio::test]
async fn row_schema_fills_dictionary_from_key_and_value() {
    let command = QueueCommand::new(vec![
        vec![record(&[("id", Value::Int(1))])],
        vec![
            record(&[
                ("id", Value::Int(1)),
                ("contactId", Value::Int(1)),
                ("key", Value::from("k0")),
                ("value", Value::from("light")),
            ]),
            record(&[
                ("id", Value::Int(1)),
                ("contactId", Value::Int(1)),
                ("key", Value::from("k1")),
                ("value", Value::from("dark")),
            ]),
        ],
    ]);
    let (item, sql) = join_once(
        command,
        row_options("Contact", named_schema("Contact", &[("id", true)])),
        row_options(
            "ContactSettings",
            named_schema(
                "ContactSettings",
                &[("contactId", false), ("key", true), ("value", false)],
            ),
        ),
        Enrichment::new(
            "settings",
            "id",
            "contactId",
            Some("value".into()),
            EnrichmentPropertyType::Dictionary,
        )
        .with_dictionary_key("key"),
    )
    .await;
    let mut keys = cells(&item, "settings", "key");
    keys.sort_by(|left, right| left.wire_text().cmp(&right.wire_text()));
    assert_eq!(keys, [Value::from("k0"), Value::from("k1")], "{sql:?}");
    assert!(sql[1].contains("key"), "{sql:?}");
    assert!(sql[1].contains("value"), "{sql:?}");
}

#[tokio::test]
async fn empty_row_schema_drops_dictionary_values() {
    let command = QueueCommand::new(vec![
        vec![record(&[("id", Value::Int(1))])],
        vec![
            record(&[("id", Value::Int(1)), ("contactId", Value::Int(1))]),
            record(&[("id", Value::Int(1)), ("contactId", Value::Int(1))]),
        ],
    ]);
    let (item, sql) = join_once(
        command,
        row_options("Contact", Schema::default()),
        row_options("ContactSettings", Schema::default()),
        Enrichment::new(
            "settings",
            "id",
            "contactId",
            Some("value".into()),
            EnrichmentPropertyType::Dictionary,
        )
        .with_dictionary_key("key"),
    )
    .await;
    assert!(
        decode_rows(item.get("settings")).is_empty(),
        "{sql:?} {:?}",
        item.get("settings")
    );
    assert!(!sql[1].contains("key"), "{sql:?}");
    assert!(!sql[1].contains("value"), "{sql:?}");
}

#[derive(Clone, Default, Facet)]
struct Address {
    id: i64,
    contact_id: i64,
    city: String,
}

impl SchemaObject for Address {}

#[derive(Clone, Default, Facet)]
struct Contact {
    id: i64,
    first_name: String,
    addresses: Vec<Address>,
}

impl SchemaObject for Contact {}

#[tokio::test]
async fn join_uses_contacts_id_not_contacts_contact_id() {
    assert!(
        SchemaOf::from::<Contact>().columns.contains_key("contact_id"),
        "{:?}",
        SchemaOf::from::<Contact>().columns.keys().collect::<Vec<_>>()
    );
    let command = QueueCommand::new(vec![
        vec![record(&[("id", Value::Int(1))])],
        vec![record(&[
            ("id", Value::Int(1)),
            ("Addressid", Value::Int(10)),
            ("contact_id", Value::Int(1)),
        ])],
    ]);
    let entities: Arc<dyn Mapper<String, String> + Send + Sync> = Arc::new(DictionaryMapper::new([
        ("Contact".to_string(), "contacts".to_string()),
        ("Address".to_string(), "addresses".to_string()),
    ]));
    let mut parent = row_options("Contact", named_schema("Contact", &[("id", true)]));
    parent.entity_mapper = Some(Arc::clone(&entities));
    parent.property_mappings = Some(Arc::new(DictionaryMapper::new([(
        "contact_id".to_string(),
        "contact_id".to_string(),
    )])));
    let mut child = row_options(
        "Address",
        named_schema("Address", &[("id", true), ("contact_id", false)]),
    );
    child.entity_mapper = Some(entities);
    child.property_mappings = parent.property_mappings.clone();
    let (_, sql) = join_once(
        command,
        parent,
        child,
        Enrichment::new(
            "addresses",
            "id",
            "contact_id",
            None,
            EnrichmentPropertyType::List,
        ),
    )
    .await;
    assert!(sql[1].contains("contacts.id"), "{sql:?}");
    assert!(sql[1].contains("addresses.contact_id"), "{sql:?}");
    assert!(!sql[1].contains("contacts.contact_id"), "{sql:?}");
}

#[derive(Clone, Default, Facet)]
struct Street {
    id: i64,
    contact_id: i64,
    city: String,
}

impl SchemaObject for Street {
    fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> crate::Result<()> {
        self.id = crate::assign_i64(from, "id", cells)?;
        self.contact_id = crate::assign_i64(from, "contact_id", cells)?;
        self.city = crate::assign_string(from, "city", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> Row {
        let mut row = Row::new();
        row.insert("id".into(), Value::from(self.id));
        row.insert("contact_id".into(), Value::from(self.contact_id));
        row.insert("city".into(), Value::from(self.city.clone()));
        row
    }
}

#[tokio::test]
async fn schema_of_omits_string_fields_from_the_join() {
    let schema = SchemaOf::from::<Street>();
    assert!(!schema.columns.contains_key("city"), "{:?}", schema.columns.keys().collect::<Vec<_>>());
    let command = QueueCommand::new(vec![
        vec![record(&[("id", Value::Int(1))])],
        vec![
            record(&[
                ("id", Value::Int(1)),
                ("Streetid", Value::Int(10)),
                ("contact_id", Value::Int(1)),
            ]),
            record(&[
                ("id", Value::Int(1)),
                ("Streetid", Value::Int(11)),
                ("contact_id", Value::Int(1)),
            ]),
        ],
    ]);
    let (item, sql) = join_once(
        command,
        row_options("Contact", named_schema("Contact", &[("id", true)])),
        row_options("Street", schema),
        Enrichment::new(
            "streets",
            "id",
            "contact_id",
            None,
            EnrichmentPropertyType::List,
        ),
    )
    .await;
    assert_eq!(decode_rows(item.get("streets")).len(), 2, "{sql:?}");
    assert!(!sql[1].contains("city"), "{sql:?}");
    assert!(sql[1].contains("Street.id"), "{sql:?}");
}

#[tokio::test]
async fn row_new_leaves_schema_empty() {
    let connection = MockConnection::with_command(QueueCommand::new(vec![]));
    let repo = CRUDRepository::<Row>::new(connection, row_options("Address", Schema::default())).unwrap();
    assert!(
        repo.schema().columns.is_empty(),
        "{:?}",
        repo.schema().columns.keys().collect::<Vec<_>>()
    );
}

#[tokio::test]
async fn row_schema_selects_id_column_without_is_id() {
    let command = QueueCommand::new(vec![
        vec![record(&[("id", Value::Int(1))])],
        vec![
            record(&[
                ("id", Value::Int(1)),
                ("Addressid", Value::Int(10)),
                ("contactId", Value::Int(1)),
                ("city", Value::from("Town")),
            ]),
            record(&[
                ("id", Value::Int(1)),
                ("Addressid", Value::Int(11)),
                ("contactId", Value::Int(1)),
                ("city", Value::from("Other")),
            ]),
        ],
    ]);
    let (item, sql) = join_once(
        command,
        row_options("Contact", named_schema("Contact", &[("id", true)])),
        row_options(
            "Address",
            named_schema(
                "Address",
                &[("id", false), ("contactId", false), ("city", false)],
            ),
        ),
        Enrichment::new(
            "addresses",
            "id",
            "contactId",
            None,
            EnrichmentPropertyType::List,
        ),
    )
    .await;
    assert_eq!(
        cells(&item, "addresses", "city"),
        [Value::from("Town"), Value::from("Other")],
        "{sql:?}"
    );
    assert!(sql[1].contains("city"), "{sql:?}");
    assert!(sql[1].contains("Address.id"), "{sql:?}");
}

async fn join_all(
    command: Arc<QueueCommand>,
    parent: CRUDRepositoryOptions,
    child: CRUDRepositoryOptions,
    enrichment: Enrichment,
) -> (Vec<Row>, Vec<String>) {
    let connection = MockConnection::with_command(command.clone());
    let mut parents = CRUDRepository::<Row>::new(connection.clone(), parent.clone()).unwrap();
    let children = Arc::new(CRUDRepository::<Row>::new(connection.clone(), child).unwrap());
    let join_parent = Arc::new(CRUDRepository::<Row>::new(connection, parent).unwrap());
    parents.add_enriched(
        enrichment,
        children,
        Some(Arc::new(FlatToNestedEnrichmentStrategy::new(join_parent))),
    );
    let items = parents
        .read(None, None)
        .try_collect::<Vec<_>>()
        .await
        .unwrap();
    (items, command.texts.lock().expect("texts").clone())
}

#[tokio::test]
async fn two_parents_row_schema_keeps_each_child() {
    let command = QueueCommand::new(vec![
        vec![record(&[("id", Value::Int(1))]), record(&[("id", Value::Int(2))])],
        vec![
            record(&[
                ("id", Value::Int(1)),
                ("Addressid", Value::Int(10)),
                ("contactId", Value::Int(1)),
                ("city", Value::from("Town")),
            ]),
            record(&[
                ("id", Value::Int(1)),
                ("Addressid", Value::Int(11)),
                ("contactId", Value::Int(1)),
                ("city", Value::from("Other")),
            ]),
            record(&[
                ("id", Value::Int(2)),
                ("Addressid", Value::Int(20)),
                ("contactId", Value::Int(2)),
                ("city", Value::from("West")),
            ]),
            record(&[
                ("id", Value::Int(2)),
                ("Addressid", Value::Int(21)),
                ("contactId", Value::Int(2)),
                ("city", Value::from("East")),
            ]),
        ],
    ]);
    let (items, sql) = join_all(
        command,
        row_options("Contact", named_schema("Contact", &[("id", true)])),
        row_options(
            "Address",
            named_schema("Address", &[("id", true), ("contactId", false), ("city", false)]),
        ),
        Enrichment::new(
            "addresses",
            "id",
            "contactId",
            None,
            EnrichmentPropertyType::List,
        ),
    )
    .await;
    assert_eq!(items.len(), 2, "{sql:?}");
    assert_eq!(
        cells(&items[0], "addresses", "city"),
        [Value::from("Town"), Value::from("Other")],
        "{sql:?}"
    );
    assert_eq!(
        cells(&items[1], "addresses", "city"),
        [Value::from("West"), Value::from("East")],
        "{sql:?}"
    );
}

#[tokio::test]
async fn two_parents_empty_row_schema_collapses_each_list() {
    let command = QueueCommand::new(vec![
        vec![record(&[("id", Value::Int(1))]), record(&[("id", Value::Int(2))])],
        vec![
            record(&[("id", Value::Int(1)), ("contactId", Value::Int(1))]),
            record(&[("id", Value::Int(1)), ("contactId", Value::Int(1))]),
            record(&[("id", Value::Int(2)), ("contactId", Value::Int(2))]),
            record(&[("id", Value::Int(2)), ("contactId", Value::Int(2))]),
        ],
    ]);
    let (items, sql) = join_all(
        command,
        row_options("Contact", Schema::default()),
        row_options("Address", Schema::default()),
        Enrichment::new(
            "addresses",
            "id",
            "contactId",
            None,
            EnrichmentPropertyType::List,
        ),
    )
    .await;
    assert_eq!(items.len(), 2, "{sql:?}");
    assert_eq!(
        decode_rows(items[0].get("addresses")).len(),
        1,
        "{sql:?} {:?}",
        items[0].get("addresses")
    );
    assert_eq!(
        decode_rows(items[1].get("addresses")).len(),
        1,
        "{sql:?} {:?}",
        items[1].get("addresses")
    );
    assert!(!sql[1].contains("city"), "{sql:?}");
}
