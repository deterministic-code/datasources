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
use crate::repository::IReadonlyRepository;
use crate::response::Response;
use crate::result::Result;
use crate::row::Row;
use crate::schema::{Schema, SchemaColumn};
use crate::value::Value;
use crate::{Enrichment, EnrichmentPropertyType, FlatToNestedEnrichmentStrategy};
use async_trait::async_trait;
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
