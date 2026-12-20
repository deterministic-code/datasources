use crate::{
    BatchCommandIBulkWriteStrategy, BulkCRUDRepository, CRUDRepositoryOptions, DictionaryMapper, Driver,
    IsolationLevel, MockCommand, MockConnection, MockTransaction, RowTypeConverter, Schema, SchemaColumn,
    SingleCommandIBulkWriteStrategy, StoredProcedureBulkWriteStrategy, TypeConverter, Value, register,
};
use chrono::{TimeZone, Utc};
use rust_decimal::Decimal;
use std::sync::Arc;
use uuid::Uuid;

fn row(pairs: &[(&str, Value)]) -> crate::Row {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), value.clone()))
        .collect()
}

fn parents(strategy: Arc<dyn crate::BulkWriteStrategy>) -> (BulkCRUDRepository, Arc<MockCommand>) {
    let command = Arc::new(MockCommand::new());
    let connection = MockConnection::with_command_provider(command.clone(), "memory");
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "parents".into();
    options.read_properties = vec!["id".into(), "label".into()];
    options.row_converter = Some(RowTypeConverter::from(std::collections::HashMap::new(), &std::collections::HashMap::new()));
    let repo = BulkCRUDRepository::with_strategy(connection, options, strategy).unwrap();
    (repo, command)
}

#[tokio::test]
async fn single_command_i_bulk_write_strategy_writes_one_statement_per_row() {
    let (repo, command) = parents(Arc::new(SingleCommandIBulkWriteStrategy::new()));
    *command.response.lock().unwrap() = crate::Response::new(Value::Int(9), 1, None);
    let mut created = [
        row(&[("label", Value::from("a"))]),
        row(&[("label", Value::from("b"))]),
    ];
    repo.create_bulk(&mut created).await.unwrap();
    repo.update_bulk(
        &[
            row(&[("id", Value::Int(1)), ("label", Value::from("a"))]),
            row(&[("id", Value::Int(2)), ("label", Value::from("b"))]),
        ],
        None,
    )
    .await
    .unwrap();
    repo.delete_bulk(
        &[
            row(&[("id", Value::Int(1)), ("label", Value::from("a"))]),
            row(&[("id", Value::Int(2)), ("label", Value::from("b"))]),
        ],
        None,
    )
    .await
    .unwrap();
    let logs = command.execute_logs.lock().unwrap();
    assert_eq!(logs.len(), 6);
    assert_eq!(logs[0].0, "INSERT INTO parents (label) VALUES ($label)");
    assert_eq!(logs[1].0, "INSERT INTO parents (label) VALUES ($label)");
    assert_eq!(
        logs[2].0,
        "UPDATE parents SET label = $label WHERE id = $id"
    );
    assert_eq!(
        logs[3].0,
        "UPDATE parents SET label = $label WHERE id = $id"
    );
    assert_eq!(logs[4].0, "DELETE FROM parents WHERE id = $id");
    assert_eq!(logs[5].0, "DELETE FROM parents WHERE id = $id");
}

#[tokio::test]
async fn batch_command_i_bulk_write_strategy_joins_statements() {
    let (repo, command) = parents(Arc::new(BatchCommandIBulkWriteStrategy::new()));
    let mut created = [
        row(&[("label", Value::from("a"))]),
        row(&[("label", Value::from("b"))]),
    ];
    repo.create_bulk(&mut created).await.unwrap();
    {
        let logs = command.reader_logs.lock().unwrap();
        assert_eq!(logs.len(), 1);
        assert_eq!(
            logs[0].0,
            "INSERT INTO parents (label) VALUES ($label__0), ($label__1)"
        );
        assert_eq!(logs[0].1[0].name, "label__0");
        assert_eq!(logs[0].1[0].value, Value::from("a"));
        assert_eq!(logs[0].1[1].name, "label__1");
        assert_eq!(logs[0].1[1].value, Value::from("b"));
    }
    repo.update_bulk(
        &[
            row(&[("id", Value::Int(1)), ("label", Value::from("a"))]),
            row(&[("id", Value::Int(2)), ("label", Value::from("b"))]),
        ],
        None,
    )
    .await
    .unwrap();
    repo.delete_bulk(
        &[row(&[("id", Value::Int(1))]), row(&[("id", Value::Int(2))])],
        None,
    )
    .await
    .unwrap();
    let logs = command.execute_logs.lock().unwrap();
    assert_eq!(
        logs[0].0,
        "UPDATE parents SET label = data.label FROM (SELECT $label__0 AS label, $id__0 AS id UNION ALL SELECT $label__1 AS label, $id__1 AS id) AS data WHERE parents.id = data.id"
    );
    assert_eq!(
        logs[0]
            .1
            .iter()
            .map(|parameter| parameter.name.as_str())
            .collect::<Vec<_>>(),
        ["label__0", "id__0", "label__1", "id__1"]
    );
    assert_eq!(
        logs[1].0,
        "DELETE FROM parents WHERE id IN ($id__0, $id__1)"
    );
    assert_eq!(
        logs[1]
            .1
            .iter()
            .map(|parameter| parameter.name.as_str())
            .collect::<Vec<_>>(),
        ["id__0", "id__1"]
    );
}

#[tokio::test]
async fn stored_procedure_bulk_write_strategy_sends_one_json_call() {
    let (repo, command) = parents(Arc::new(StoredProcedureBulkWriteStrategy::new(
        "bulk_create_parent",
        "bulk_update_parent",
        "bulk_delete_parent",
    )));
    let mut created = [
        row(&[("label", Value::from("a"))]),
        row(&[("label", Value::from("b"))]),
    ];
    repo.create_bulk(&mut created).await.unwrap();
    repo.update_bulk(
        &[
            row(&[("id", Value::Int(1)), ("label", Value::from("a"))]),
            row(&[("id", Value::Int(2)), ("label", Value::from("b"))]),
        ],
        None,
    )
    .await
    .unwrap();
    repo.delete_bulk(
        &[
            row(&[("id", Value::Int(1)), ("label", Value::from(""))]),
            row(&[("id", Value::Int(2)), ("label", Value::from(""))]),
        ],
        None,
    )
    .await
    .unwrap();
    let logs = command.execute_logs.lock().unwrap();
    assert_eq!(logs.len(), 3);
    assert_eq!(logs[0].0, "CALL bulk_create_parent($payload, $ids)");
    assert_eq!(logs[0].1[0].name, "payload");
    assert_eq!(
        logs[0].1[0].value,
        Value::from(r#"[{"label":"a"},{"label":"b"}]"#)
    );
    assert_eq!(logs[1].0, "CALL bulk_update_parent($payload)");
    assert_eq!(
        logs[1].1[0].value,
        Value::from(r#"[{"id":1,"label":"a"},{"id":2,"label":"b"}]"#)
    );
    assert_eq!(logs[2].0, "CALL bulk_delete_parent($payload)");
    assert_eq!(
        logs[2].1[0].value,
        Value::from(r#"[{"id":1,"label":""},{"id":2,"label":""}]"#)
    );
}

#[tokio::test]
async fn stored_procedure_create_writes_generated_ids_onto_items() {
    let (repo, command) = parents(Arc::new(StoredProcedureBulkWriteStrategy::new(
        "bulk_create_parent",
        "bulk_update_parent",
        "bulk_delete_parent",
    )));
    *command.response.lock().unwrap() = crate::Response::new(
        Value::Null,
        2,
        Some(vec![
            crate::Parameter::new("payload", Value::from("[]")),
            crate::Parameter::with_direction(
                "ids",
                Value::from("[7,8]"),
                crate::ParameterDirection::InputOutput,
            ),
        ]),
    );
    let mut created = [
        row(&[("label", Value::from("a"))]),
        row(&[("label", Value::from("b"))]),
    ];
    repo.create_bulk(&mut created).await.unwrap();
    assert_eq!(created[0].get("id"), Some(&Value::Int(7)));
    assert_eq!(created[1].get("id"), Some(&Value::Int(8)));
}

#[tokio::test]
async fn payload_encodes_scalars() {
    let command = Arc::new(MockCommand::new());
    let connection = MockConnection::with_command_provider(command.clone(), "memory");
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "parents".into();
    options.ids = vec!["id".into()];
    options.read_properties = vec![
        "amount".into(),
        "blob".into(),
        "count".into(),
        "created".into(),
        "flag".into(),
        "label".into(),
        "price".into(),
        "token".into(),
    ];
    options.row_converter = Some(RowTypeConverter::from(std::collections::HashMap::new(), &std::collections::HashMap::new()));
    let repo = BulkCRUDRepository::with_strategy(
        connection,
        options,
        Arc::new(StoredProcedureBulkWriteStrategy::new(
            "create_scalar",
            "update_scalar",
            "delete_scalar",
        )),
    )
    .unwrap();
    let created = Utc.with_ymd_and_hms(2024, 6, 1, 0, 0, 0).unwrap();
    let mut items = [row(&[
        ("amount", Value::Float(1.25)),
        ("blob", Value::Binary(vec![1, 2, 3])),
        ("count", Value::Int(2)),
        ("created", Value::DateTime(created)),
        ("flag", Value::Bool(true)),
        ("price", Value::Decimal(Decimal::new(105, 1))),
        (
            "token",
            Value::Uuid(Uuid::parse_str("3f2504e0-4f89-11d3-9a0c-0305e82c3301").unwrap()),
        ),
    ])];
    repo.create_bulk(&mut items).await.unwrap();
    let logs = command.execute_logs.lock().unwrap();
    assert_eq!(
        logs[0].1[0].value,
        Value::from(
            r#"[{"amount":1.25,"blob":"AQID","count":2,"created":"2024-06-01T00:00:00.0000000Z","flag":true,"label":null,"price":"10.5","token":"3f2504e0-4f89-11d3-9a0c-0305e82c3301"}]"#
        )
    );
}

struct Stamp;

impl TypeConverter<Value, Value> for Stamp {
    fn convert(&self, from: &Value) -> crate::Result<Value> {
        Ok(match from {
            Value::DateTime(_) => Value::from("2024-06-01 00:00:00.000"),
            other => other.clone(),
        })
    }

    fn reverse_convert(&self, to: &Value) -> crate::Result<Value> {
        Ok(to.clone())
    }
}

struct StampDriver;

impl Driver for StampDriver {
    fn connection(&self, _: Option<&std::collections::HashMap<String, String>>) -> Arc<dyn crate::Connection> {
        MockConnection::new()
    }

    fn command(&self, connection: Arc<dyn crate::Connection>) -> Arc<dyn crate::Command> {
        connection.create_command()
    }

    fn transaction(
        &self,
        _: Arc<dyn crate::Connection>,
        isolation: IsolationLevel,
    ) -> Arc<dyn crate::Transaction> {
        let txn = MockTransaction::new_unbound();
        txn.set_isolation(isolation);
        Arc::new(txn)
    }

    fn row_type_converters(
        &self,
    ) -> crate::converters::RowTypeConverters {
        crate::converters::row_type_converters_from([
            (
                "DateTime<Utc>",
                "String",
                Box::new(Stamp) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
            ),
            (
                "String",
                "DateTime<Utc>",
                Box::new(Stamp) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
            ),
        ])
    }
}

#[tokio::test]
async fn stored_procedure_payload_reverse_converts_datetime() {
    register("stamp", Arc::new(StampDriver));
    let command = Arc::new(MockCommand::new());
    let connection = MockConnection::with_command_provider(command.clone(), "stamp");
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "parents".into();
    options.read_properties = vec!["created".into()];
    options.schema = Schema::new(std::collections::HashMap::from([(
        "created".into(),
        SchemaColumn::new("datetime"),
    )]));
    let repo = BulkCRUDRepository::with_strategy(
        connection,
        options,
        Arc::new(StoredProcedureBulkWriteStrategy::new(
            "create_dated",
            "update_dated",
            "delete_dated",
        )),
    )
    .unwrap();
    let created = Utc.with_ymd_and_hms(2024, 6, 1, 0, 0, 0).unwrap();
    let mut items = [row(&[("created", Value::DateTime(created))])];
    repo.create_bulk(&mut items).await.unwrap();
    let logs = command.execute_logs.lock().unwrap();
    let payload = match &logs[0].1[0].value {
        Value::Text(text) => text.clone(),
        other => panic!("{other:?}"),
    };
    assert!(payload.contains(r#""created":"2024-06-01 00:00:00.000""#), "{payload}");
    assert!(!payload.contains("2024-06-01T00:00:00"), "{payload}");
    assert_eq!(
        Stamp.convert(&Value::DateTime(created)).unwrap(),
        Value::from("2024-06-01 00:00:00.000")
    );
}

#[tokio::test]
async fn empty_list_does_not_execute() {
    for strategy in [
        Arc::new(SingleCommandIBulkWriteStrategy::new()) as Arc<dyn crate::BulkWriteStrategy>,
        Arc::new(BatchCommandIBulkWriteStrategy::new()),
        Arc::new(StoredProcedureBulkWriteStrategy::new(
            "create_parent",
            "update_parent",
            "delete_parent",
        )),
    ] {
        let (repo, command) = parents(strategy);
        let created = repo.create_bulk(&mut []).await.unwrap();
        let updated = repo.update_bulk(&[], None).await.unwrap();
        let deleted = repo.delete_bulk(&[], None).await.unwrap();
        assert!(command.execute_logs.lock().unwrap().is_empty());
        assert!(created.is_empty());
        assert_eq!(updated.rows_affected, 0);
        assert_eq!(deleted.rows_affected, 0);
    }
}

#[tokio::test]
async fn create_bulk_returns_composite_ids() {
    let command = Arc::new(MockCommand::new());
    let connection = MockConnection::with_command_provider(command, "memory");
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "coded".into();
    options.ids = vec!["code".into(), "code_extra".into()];
    options.row_converter = Some(RowTypeConverter::from(std::collections::HashMap::new(), &std::collections::HashMap::new()));
    let repo = BulkCRUDRepository::new(connection, options).unwrap();
    let ids = repo
        .create_bulk(&mut [
            row(&[
                ("code", Value::from("a")),
                ("code_extra", Value::from("ab")),
                ("label", Value::from("one")),
            ]),
            row(&[
                ("code", Value::from("b")),
                ("code_extra", Value::from("ba")),
                ("label", Value::from("two")),
            ]),
        ])
        .await
        .unwrap();
    assert_eq!(ids.len(), 2);
    assert_eq!(ids[0].get("code"), Some(&Value::from("a")));
    assert_eq!(ids[0].get("code_extra"), Some(&Value::from("ab")));
    assert_eq!(ids[1].get("code"), Some(&Value::from("b")));
    assert_eq!(ids[1].get("code_extra"), Some(&Value::from("ba")));
}

fn family(
    parents: Arc<dyn crate::BulkWriteStrategy>,
    children: Arc<dyn crate::BulkWriteStrategy>,
) -> (BulkCRUDRepository, Arc<MockCommand>) {
    let command = Arc::new(MockCommand::new());
    let connection = MockConnection::with_command_provider(command.clone(), "memory");
    let mut child_options = CRUDRepositoryOptions::default();
    child_options.entity = "children".into();
    child_options.row_converter = Some(RowTypeConverter::from(std::collections::HashMap::new(), &std::collections::HashMap::new()));
    let children_repo = Arc::new(
        BulkCRUDRepository::with_strategy(connection.clone(), child_options, children).unwrap(),
    );
    let mut parent_options = CRUDRepositoryOptions::default();
    parent_options.entity = "parents".into();
    parent_options.row_converter = Some(RowTypeConverter::from(std::collections::HashMap::new(), &std::collections::HashMap::new()));
    let mut parents_repo =
        BulkCRUDRepository::with_strategy(connection, parent_options, parents).unwrap();
    parents_repo.add_enriched(
        crate::Enrichment::new(
            "children",
            "id",
            "parent_id",
            None,
            crate::EnrichmentPropertyType::List,
        ),
        children_repo,
        None,
    );
    (parents_repo, command)
}

#[tokio::test]
async fn batch_persists_children_in_one_command() {
    let (repo, command) = family(
        Arc::new(BatchCommandIBulkWriteStrategy::new()),
        Arc::new(BatchCommandIBulkWriteStrategy::new()),
    );
    repo.create_bulk(&mut [
        row(&[
            ("id", Value::Int(1)),
            ("label", Value::from("a")),
            (
                "children",
                crate::default_write_enrichment_strategy::encode_rows(&[row(&[
                    ("id", Value::Int(10)),
                    ("label", Value::from("x")),
                ])]),
            ),
        ]),
        row(&[
            ("id", Value::Int(2)),
            ("label", Value::from("b")),
            (
                "children",
                crate::default_write_enrichment_strategy::encode_rows(&[row(&[
                    ("id", Value::Int(11)),
                    ("label", Value::from("y")),
                ])]),
            ),
        ]),
    ])
    .await
    .unwrap();
    let logs = command.execute_logs.lock().unwrap();
    assert_eq!(logs.len(), 2);
    assert!(logs[0].0.contains("INSERT INTO parents"));
    assert!(logs[1].0.contains("INSERT INTO children"));
    assert!(logs[1].0.contains("label__0"));
    assert!(logs[1].0.contains("label__1"));
}

#[tokio::test]
async fn batch_create_child_insert_includes_mapped_foreign_key() {
    let command = Arc::new(MockCommand::new());
    let connection = MockConnection::with_command_provider(command.clone(), "memory");
    let mut child_options = CRUDRepositoryOptions::default();
    child_options.entity = "contact_settings".into();
    child_options.ids = vec!["contactId".into(), "key".into()];
    child_options.read_properties = vec!["contactId".into(), "key".into(), "value".into()];
    child_options.property_mappings = Some(Arc::new(DictionaryMapper::new([(
        "contactId".to_string(),
        "contact_id".to_string(),
    )])));
    child_options.row_converter = Some(RowTypeConverter::from(std::collections::HashMap::new(), &std::collections::HashMap::new()));
    let settings_repo = Arc::new(
        BulkCRUDRepository::with_strategy(
            connection.clone(),
            child_options,
            Arc::new(BatchCommandIBulkWriteStrategy::new()),
        )
        .unwrap(),
    );
    let mut parent_options = CRUDRepositoryOptions::default();
    parent_options.entity = "contacts".into();
    parent_options.read_properties = vec!["id".into()];
    parent_options.row_converter = Some(RowTypeConverter::from(std::collections::HashMap::new(), &std::collections::HashMap::new()));
    let mut contacts_repo = BulkCRUDRepository::with_strategy(
        connection,
        parent_options,
        Arc::new(BatchCommandIBulkWriteStrategy::new()),
    )
    .unwrap();
    contacts_repo.add_enriched(
        crate::Enrichment::new(
            "settings",
            "id",
            "contactId",
            None,
            crate::EnrichmentPropertyType::List,
        ),
        settings_repo,
        None,
    );
    contacts_repo
        .create_bulk(&mut [row(&[
            ("id", Value::Int(1)),
            (
                "settings",
                crate::default_write_enrichment_strategy::encode_rows(&[row(&[
                    ("key", Value::from("k1")),
                    ("value", Value::from("light")),
                ])]),
            ),
        ])])
        .await
        .unwrap();
    let logs = command.execute_logs.lock().unwrap();
    let insert = logs
        .iter()
        .find(|(text, _)| text.contains("INSERT INTO contact_settings"))
        .expect("child insert");
    assert!(insert.0.contains("contact_id"), "{}", insert.0);
    assert!(insert.0.contains("key"), "{}", insert.0);
    assert!(insert.0.contains("value"), "{}", insert.0);
}

#[tokio::test]
async fn stored_procedure_persists_children_in_one_call() {
    let (repo, command) = family(
        Arc::new(StoredProcedureBulkWriteStrategy::new(
            "bulk_create_parent",
            "bulk_update_parent",
            "bulk_delete_parent",
        )),
        Arc::new(StoredProcedureBulkWriteStrategy::new(
            "bulk_create_child",
            "bulk_update_child",
            "bulk_delete_child",
        )),
    );
    repo.create_bulk(&mut [
        row(&[
            ("id", Value::Int(1)),
            ("label", Value::from("a")),
            (
                "children",
                crate::default_write_enrichment_strategy::encode_rows(&[row(&[
                    ("id", Value::Int(10)),
                    ("label", Value::from("x")),
                ])]),
            ),
        ]),
        row(&[
            ("id", Value::Int(2)),
            ("label", Value::from("b")),
            (
                "children",
                crate::default_write_enrichment_strategy::encode_rows(&[row(&[
                    ("id", Value::Int(11)),
                    ("label", Value::from("y")),
                ])]),
            ),
        ]),
    ])
    .await
    .unwrap();
    let logs = command.execute_logs.lock().unwrap();
    assert_eq!(logs.len(), 2);
    assert_eq!(logs[0].0, "CALL bulk_create_parent($payload, $ids)");
    assert_eq!(logs[1].0, "CALL bulk_create_child($payload, $ids)");
}

#[tokio::test]
async fn batch_create_stamps_generated_parent_id_when_children_are_present() {
    let (repo, command) = family(
        Arc::new(BatchCommandIBulkWriteStrategy::new()),
        Arc::new(BatchCommandIBulkWriteStrategy::new()),
    );
    *command.reader_rows.lock().unwrap() = vec![row(&[("id", Value::Int(7))])];
    let mut items = [row(&[
        ("label", Value::from("a")),
        (
            "children",
            crate::default_write_enrichment_strategy::encode_rows(&[row(&[(
                "label",
                Value::from("x"),
            )])]),
        ),
    ])];
    repo.create_bulk(&mut items).await.unwrap();
    assert_eq!(items[0].get("id"), Some(&Value::Int(7)));
    let logs = command.reader_logs.lock().unwrap();
    assert!(logs[1].0.contains("INSERT INTO children"));
}
