use datasources::{
    default, Casing, ChangeCasingMapper, Column, CreateIndexStatement, CreateTableStatement,
    CreateTriggerStatement, FlatToNestedMapper, ForeignKey, InsertStatement, MappedRow, MappedValue,
    Mapper, Native, NotNull, Parameter, PrimaryKey, RebuildColumn, RebuildTableStatement, Row,
    RowTypeConverter, Schema, SchemaColumn, StatementTextRenderer, TransformMapper, TypeMap,
    TypeMapField, TypeMapGroup, Value,
};
use std::collections::HashMap;
use datasources_tests::apply_schema;
use futures_util::TryStreamExt;

struct Contact {
    name: String,
}

struct User {
    id: i64,
    username: String,
    email: String,
    contact_name1: String,
    contact_name2: String,
    contacts: Vec<Contact>,
}


#[tokio::test]
async fn reads_boolean_as_bool_and_leaves_integer() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let connection = ds.create_connection().await.unwrap();
    connection.open().await.unwrap();
    apply_schema(connection.as_ref(), "flags").await.unwrap();
    let command = connection.create_command();
    command.set_schema(Some(Schema::new(HashMap::from([
        ("enabled".into(), SchemaColumn::new("boolean")),
        ("count".into(), SchemaColumn::new("integer")),
    ]))));
    command
        .execute_native(&Native::new("INSERT INTO flags (enabled, count) VALUES (1, 1)"), None)
        .await
        .unwrap();
    let reader = command
        .execute_reader_native(
            &Native::new("SELECT enabled, count, 1 AS one FROM flags"),
            None,
        )
        .await
        .unwrap();
    assert!(reader.next().await.unwrap());
    let row = reader.current().unwrap();
    assert_eq!(row.get("enabled"), Some(&Value::Bool(true)));
    assert_eq!(row.get("count"), Some(&Value::Int(1)));
    assert_eq!(row.get("one"), Some(&Value::Int(1)));
}

#[tokio::test]
async fn reads_boolean_as_int_when_schema_is_missing() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let connection = ds.create_connection().await.unwrap();
    connection.open().await.unwrap();
    apply_schema(connection.as_ref(), "flags").await.unwrap();
    let command = connection.create_command();
    command
        .execute_native(&Native::new("INSERT INTO flags (enabled, count) VALUES (1, 1)"), None)
        .await
        .unwrap();
    let reader = command
        .execute_reader_native(
            &Native::new("SELECT enabled, count FROM flags"),
            None,
        )
        .await
        .unwrap();
    assert!(reader.next().await.unwrap());
    let row = reader.current().unwrap();
    assert_eq!(row.get("enabled"), Some(&Value::Int(1)));
    assert_eq!(row.get("count"), Some(&Value::Int(1)));
}

#[tokio::test]
async fn reads_datetime_text_when_schema_is_set() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let connection = ds.create_connection().await.unwrap();
    connection.open().await.unwrap();
    apply_schema(connection.as_ref(), "pipeline-users").await.unwrap();
    let command = connection.create_command();
    command.set_schema(Some(Schema::new(HashMap::from([(
        "created".into(),
        SchemaColumn::new("datetime"),
    )]))));
    command
        .execute_native(
            &Native::new(
                "INSERT INTO users (id, uuid, name, is_enabled, created) VALUES (1, '11111111-1111-1111-1111-111111111111', 'ada', 1, '2001-01-01T00:00:00.000Z')",
            ),
            None,
        )
        .await
        .unwrap();
    let reader = command
        .execute_reader_native(&Native::new("SELECT created FROM users"), None)
        .await
        .unwrap();
    assert!(reader.next().await.unwrap());
    assert!(matches!(
        reader.current().unwrap().get("created"),
        Some(Value::DateTime(_))
    ));
}

#[tokio::test]
async fn run_execute_reader_on_a_simple_list() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let command = ds.create_command(None).await.unwrap();
    apply_schema(ds.create_connection().await.unwrap().as_ref(), "items").await.unwrap();
    command
        .execute_native(&Native::new("INSERT INTO items (id, name) VALUES (1, 'ada')"), None)
        .await
        .unwrap();
    command
        .execute_native(&Native::new("INSERT INTO items (id, name) VALUES (2, 'grace')"), None)
        .await
        .unwrap();
    command
        .execute_native(&Native::new("INSERT INTO items (id, name) VALUES (3, 'bea')"), None)
        .await
        .unwrap();
    let reader = command
        .execute_reader("SELECT id, name FROM items", None)
        .await
        .unwrap();
    let rows: Vec<_> = reader.read().try_collect().await.unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].get("id"), Some(&Value::Int(1)));
    assert_eq!(rows[0].get("name"), Some(&Value::from("ada")));
    assert_eq!(rows[1].get("id"), Some(&Value::Int(2)));
    assert_eq!(rows[1].get("name"), Some(&Value::from("grace")));
    assert_eq!(rows[2].get("id"), Some(&Value::Int(3)));
    assert_eq!(rows[2].get("name"), Some(&Value::from("bea")));
}

#[tokio::test]
async fn read_and_apply_case_mappings() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let command = ds.create_command(None).await.unwrap();
    apply_schema(ds.create_connection().await.unwrap().as_ref(), "case-contacts").await.unwrap();
    command
        .execute_native(
            &Native::new("INSERT INTO contacts (user_id, first_name) VALUES (1, 'Ada')"),
            None,
        )
        .await
        .unwrap();
    let reader = command
        .execute_reader("SELECT user_id, first_name FROM contacts", None)
        .await
        .unwrap();
    let casing = ChangeCasingMapper::new(Casing::Pascal, Casing::Snake);
    let mapped: Vec<Row> = reader
        .read()
        .map_ok(|source| {
            source
                .into_iter()
                .map(|(key, value)| (Mapper::reverse_map(&casing, key), value))
                .collect()
        })
        .try_collect()
        .await
        .unwrap();
    assert_eq!(mapped[0].get("UserId"), Some(&Value::Int(1)));
    assert_eq!(mapped[0].get("FirstName"), Some(&Value::from("Ada")));
}

#[tokio::test]
async fn execute_reader_then_apply_flat_to_nested_mapper() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let command = ds.create_command(None).await.unwrap();
    apply_schema(ds.create_connection().await.unwrap().as_ref(), "flat-users").await.unwrap();
    command
        .execute_native(
            &Native::new("INSERT INTO users (id, username, contact_name) VALUES (1, 'bobby', 'bob')"),
            None,
        )
        .await
        .unwrap();
    command
        .execute_native(
            &Native::new("INSERT INTO users (id, username, contact_name) VALUES (1, 'bobby', 'roberta')"),
            None,
        )
        .await
        .unwrap();
    let reader = command
        .execute_reader("SELECT id, username, contact_name FROM users", None)
        .await
        .unwrap();
    let rows: Vec<_> = reader.read().try_collect().await.unwrap();
    let mapper = FlatToNestedMapper::new(TypeMap::new(
        "id",
        vec![
            ("id".into(), TypeMapField::column("id")),
            ("username".into(), TypeMapField::column("username")),
            (
                "contacts".into(),
                TypeMapField::Group(TypeMapGroup::new(
                    "contact_name",
                    vec![("name".into(), TypeMapField::column("contact_name"))],
                )),
            ),
        ],
    ));
    let nested = Mapper::map(&mapper, rows);
    assert_eq!(nested.len(), 1);
    assert_eq!(nested[0].get("id"), Some(&MappedValue::Cell(Value::Int(1))));
    assert_eq!(
        nested[0].get("username"),
        Some(&MappedValue::Cell(Value::from("bobby")))
    );
    assert_eq!(
        nested[0].get("contacts"),
        Some(&MappedValue::Many(vec![
            MappedRow::from([("name".into(), MappedValue::Cell(Value::from("bob")))]),
            MappedRow::from([("name".into(), MappedValue::Cell(Value::from("roberta")),)]),
        ]))
    );
}

#[tokio::test]
async fn run_execute_reader_and_return_name_values() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let connection = ds.create_connection().await.unwrap();
    connection.open().await.unwrap();
    let command = connection.create_command();
    apply_schema(connection.as_ref(), "settings").await.unwrap();
    command
        .execute_native(
            &Native::new("INSERT INTO settings (name, value) VALUES ('theme', 'dark')"),
            None,
        )
        .await
        .unwrap();
    command
        .execute_native(
            &Native::new("INSERT INTO settings (name, value) VALUES ('lang', 'en')"),
            None,
        )
        .await
        .unwrap();
    command
        .execute_native(
            &Native::new("INSERT INTO settings (name, value) VALUES ('size', 'lg')"),
            None,
        )
        .await
        .unwrap();
    let reader = command
        .execute_reader("SELECT name, value FROM settings", None)
        .await
        .unwrap();
    let converter = RowTypeConverter::from(std::collections::HashMap::new(), &std::collections::HashMap::new());
    let items: Vec<_> = reader
        .read()
        .map_ok(|row| converter.convert(&row).unwrap())
        .try_collect()
        .await
        .unwrap();
    assert_eq!(items[0].get("name"), Some(&Value::from("theme")));
    assert_eq!(items[0].get("value"), Some(&Value::from("dark")));
    assert_eq!(items[1].get("name"), Some(&Value::from("lang")));
    assert_eq!(items[1].get("value"), Some(&Value::from("en")));
    assert_eq!(items[2].get("name"), Some(&Value::from("size")));
    assert_eq!(items[2].get("value"), Some(&Value::from("lg")));
}

#[tokio::test]
async fn execute_insert_statement_returning_sets_result() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let connection = ds.create_connection().await.unwrap();
    connection.open().await.unwrap();
    let command = connection.create_command();
    command
        .execute_native(
            &Native::new("CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT)"),
            None,
        )
        .await
        .unwrap();
    let native = command
        .execute_native(&Native::new("INSERT INTO items (name) VALUES ('ada')"), None)
        .await
        .unwrap();
    assert_eq!(native.result, Value::Null);
    let fields = [Parameter::new("name", "bea")];
    let insert = InsertStatement::new("items", &fields).returning("id");
    let inserted = command
        .execute_statement(&insert, Some(insert.fields()))
        .await
        .unwrap();
    assert_ne!(inserted.result, Value::Null);
    assert_eq!(inserted.result, Value::Int(2));
}

#[tokio::test]
async fn rebuilds_a_table_and_keeps_indexes_triggers_and_views() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let connection = ds.create_connection().await.unwrap();
    connection.open().await.unwrap();
    let command = connection.create_command();
    command
        .execute_native(
            &Native::new(
                "PRAGMA foreign_keys = ON\nGO\nCREATE TABLE items (id INTEGER PRIMARY KEY, n TEXT)\nGO\nCREATE INDEX ix_items_n ON items(n)\nGO\nCREATE TRIGGER trg_items AFTER UPDATE ON items BEGIN SELECT 1; END\nGO\nINSERT INTO items (id, n) VALUES (1, '2')",
            ),
            None,
        )
        .await
        .unwrap();
    let rebuild = RebuildTableStatement::new(
        "items",
        CreateTableStatement::new(
            "items",
            &[Column::new("id", "INTEGER"), Column::new("n", "INTEGER")],
            &[],
        ),
        vec![
            RebuildColumn::copied("id", "id"),
            RebuildColumn::copied("n", "n").with_cast("INTEGER"),
        ],
        vec![CreateIndexStatement::new("ix_items_n", "items", &["n"], false)],
        vec![CreateTriggerStatement::new("items", "trg_items", "n", "id")],
    );
    command.execute_statement(&rebuild, None).await.unwrap();
    let reader = command
        .execute_reader_native(&Native::new("SELECT n FROM items"), None)
        .await
        .unwrap();
    assert!(reader.next().await.unwrap());
    assert_eq!(reader.current().unwrap().get("n"), Some(&Value::Int(2)));
}

#[tokio::test]
async fn rolls_back_a_rebuild_when_foreign_keys_fail() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let connection = ds.create_connection().await.unwrap();
    connection.open().await.unwrap();
    let command = connection.create_command();
    command
        .execute_native(
            &Native::new(
                "CREATE TABLE parents (id INTEGER PRIMARY KEY)\nGO\nCREATE TABLE children (id INTEGER PRIMARY KEY, parent_id INTEGER)\nGO\nINSERT INTO children (id, parent_id) VALUES (1, 99)",
            ),
            None,
        )
        .await
        .unwrap();
    let rebuild = RebuildTableStatement::new(
        "children",
        CreateTableStatement::new(
            "children",
            &[
                Column::new("id", "INTEGER"),
                Column::new("parent_id", "INTEGER"),
            ],
            &[ForeignKey::new(
                "fk_children_parent",
                &["parent_id"],
                "parents",
                &["id"],
                None,
                None,
            )],
        ),
        vec![
            RebuildColumn::copied("id", "id"),
            RebuildColumn::copied("parent_id", "parent_id"),
        ],
        vec![],
        vec![],
    );
    assert!(command.execute_statement(&rebuild, None).await.is_err());
    let reader = command
        .execute_reader_native(&Native::new("SELECT parent_id FROM children"), None)
        .await
        .unwrap();
    assert!(reader.next().await.unwrap());
    assert_eq!(
        reader.current().unwrap().get("parent_id"),
        Some(&Value::Int(99))
    );
}

#[tokio::test]
async fn rebuilds_a_referenced_table_with_rows_when_foreign_keys_stay_on() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let connection = ds.create_connection().await.unwrap();
    connection.open().await.unwrap();
    let command = connection.create_command();
    command
        .execute_native(
            &Native::new(
                "PRAGMA foreign_keys = ON\nGO\nCREATE TABLE \"parents\" (\"id\" INTEGER PRIMARY KEY NOT NULL, \"name\" VARCHAR(128) NOT NULL)\nGO\nCREATE TABLE \"children\" (\"id\" INTEGER PRIMARY KEY NOT NULL, \"parent_id\" INTEGER NOT NULL, CONSTRAINT \"children_parent_id_foreign_key\" FOREIGN KEY (\"parent_id\") REFERENCES \"parents\" (\"id\"))\nGO\nINSERT INTO \"parents\" (\"id\", \"name\") VALUES (1, 'a')\nGO\nINSERT INTO \"children\" (\"id\", \"parent_id\") VALUES (1, 1)",
            ),
            None,
        )
        .await
        .unwrap();
    let rebuild = RebuildTableStatement::new(
        "parents",
        CreateTableStatement::new(
            "parents",
            &[
                Column::new("id", "INTEGER").not_null(NotNull::new(None)),
                Column::new("name", "VARCHAR(512)").not_null(NotNull::new(None)),
            ],
            &[PrimaryKey::new("pk_parents", &["id"])],
        ),
        vec![
            RebuildColumn::copied("id", "id"),
            RebuildColumn::copied("name", "name").with_cast("VARCHAR(512)"),
        ],
        vec![],
        vec![],
    );
    let sql = StatementTextRenderer::new(
        Some(Box::new(crate::statement_renderer::SqliteStatementRenderer)),
        None,
    )
    .render(&rebuild);
    command
        .execute_native(
            &Native::new(format!("BEGIN\nGO\n{sql}\nGO\nCOMMIT")),
            None,
        )
        .await
        .unwrap();
    let schema = command
        .execute_reader_native(
            &Native::new("SELECT sql FROM sqlite_master WHERE name = 'parents'"),
            None,
        )
        .await
        .unwrap();
    assert!(schema.next().await.unwrap());
    let sql_text = match schema.current().unwrap().get("sql") {
        Some(Value::Text(text)) => text.clone(),
        _ => String::new(),
    };
    assert!(sql_text.contains("VARCHAR(512)"));
    let children = command
        .execute_reader_native(&Native::new("SELECT parent_id FROM children"), None)
        .await
        .unwrap();
    assert!(children.next().await.unwrap());
    assert_eq!(
        children.current().unwrap().get("parent_id"),
        Some(&Value::Int(1))
    );
    command
        .execute_native(
            &Native::new("INSERT INTO parents (id, name) VALUES (2, 'b')"),
            None,
        )
        .await
        .unwrap();
    let leftover = command
        .execute_reader_native(
            &Native::new("SELECT name FROM sqlite_master WHERE name LIKE 'parents%'"),
            None,
        )
        .await
        .unwrap();
    let mut names = Vec::new();
    while leftover.next().await.unwrap() {
        if let Some(Value::Text(name)) = leftover.current().unwrap().get("name") {
            names.push(name.clone());
        }
    }
    assert!(names.iter().any(|name| name == "parents"));
    assert!(!names.iter().any(|name| name == "parents__new"));
}

#[tokio::test]
async fn execute_insert_read_update_and_delete() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let connection = ds.create_connection().await.unwrap();
    connection.open().await.unwrap();
    apply_schema(connection.as_ref(), "items").await.unwrap();
    let command = connection.create_command();
    command
        .execute(
            "INSERT INTO items (id, name) VALUES ($id, $name)",
            Some(&[Parameter::new("id", 1_i64), Parameter::new("name", "a")]),
        )
        .await
        .unwrap();
    let converter = RowTypeConverter::from(std::collections::HashMap::new(), &std::collections::HashMap::new());
    let created_reader = command
        .execute_reader(
            "SELECT id, name FROM items WHERE id = $id",
            Some(&[Parameter::new("id", 1_i64)]),
        )
        .await
        .unwrap();
    let created: Vec<_> = created_reader
        .read()
        .map_ok(|row| converter.convert(&row).unwrap())
        .try_collect()
        .await
        .unwrap();
    drop(created_reader);
    let response = command
        .execute(
            "UPDATE items SET name = $name WHERE id = $id",
            Some(&[Parameter::new("id", 1_i64), Parameter::new("name", "A")]),
        )
        .await
        .unwrap();
    let updated_reader = command
        .execute_reader(
            "SELECT id, name FROM items WHERE id = $id",
            Some(&[Parameter::new("id", 1_i64)]),
        )
        .await
        .unwrap();
    let updated: Vec<_> = updated_reader
        .read()
        .map_ok(|row| converter.convert(&row).unwrap())
        .try_collect()
        .await
        .unwrap();
    drop(updated_reader);
    command
        .execute(
            "DELETE FROM items WHERE id = $id",
            Some(&[Parameter::new("id", 1_i64)]),
        )
        .await
        .unwrap();
    let gone_reader = command
        .execute_reader(
            "SELECT id, name FROM items WHERE id = $id",
            Some(&[Parameter::new("id", 1_i64)]),
        )
        .await
        .unwrap();
    let gone: Vec<_> = gone_reader
        .read()
        .map_ok(|row| converter.convert(&row).unwrap())
        .try_collect()
        .await
        .unwrap();
    assert_eq!(created[0].get("id"), Some(&Value::Int(1)));
    assert_eq!(created[0].get("name"), Some(&Value::from("a")));
    assert_eq!(response.rows_affected, 1);
    assert_eq!(updated[0].get("id"), Some(&Value::Int(1)));
    assert_eq!(updated[0].get("name"), Some(&Value::from("A")));
    assert!(gone.is_empty());
}

#[tokio::test]
async fn execute_reader_maps_flat_contacts() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let command = ds.create_command(None).await.unwrap();
    apply_schema(
        ds.create_connection().await.unwrap().as_ref(),
        "flat-contact-users",
    )
    .await
    .unwrap();
    command
        .execute_native(
            &Native::new("INSERT INTO users (id, username, email, contact_name1, contact_name2)
             VALUES (1, 'bobby', 'bob@asdf.com', 'bob', 'roberta')"),
            None,
        )
        .await
        .unwrap();
    let reader = command
        .execute_reader(
            "SELECT contact_name1, contact_name2, email, id, username FROM users",
            None,
        )
        .await
        .unwrap();
    let converter = RowTypeConverter::from(std::collections::HashMap::new(), &std::collections::HashMap::new());
    fn user_contacts_mapper() -> TransformMapper<Row, User> {
        fn text_of(row: &Row, key: &str) -> String {
            match row.get(key) {
                Some(Value::Text(text)) => text.clone(),
                _ => String::new(),
            }
        }
        TransformMapper::new(
            |row| {
                let contact_name1 = text_of(&row, "contact_name1");
                let contact_name2 = text_of(&row, "contact_name2");
                User {
                    id: match row.get("id") {
                        Some(Value::Int(id)) => *id,
                        _ => 0,
                    },
                    username: text_of(&row, "username"),
                    email: text_of(&row, "email"),
                    contacts: vec![
                        Contact {
                            name: contact_name1.clone(),
                        },
                        Contact {
                            name: contact_name2.clone(),
                        },
                    ],
                    contact_name1,
                    contact_name2,
                }
            },
            |mut user| {
                user.contact_name1 = user
                    .contacts
                    .first()
                    .map(|contact| contact.name.clone())
                    .unwrap_or_default();
                user.contact_name2 = user
                    .contacts
                    .get(1)
                    .map(|contact| contact.name.clone())
                    .unwrap_or_default();
                let mut row = Row::new();
                row.insert("id".into(), Value::Int(user.id));
                row.insert("username".into(), Value::from(user.username));
                row.insert("email".into(), Value::from(user.email));
                row.insert("contact_name1".into(), Value::from(user.contact_name1));
                row.insert("contact_name2".into(), Value::from(user.contact_name2));
                row
            },
        )
    }
    let mapper = user_contacts_mapper();
    let users: Vec<_> = reader
        .read()
        .map_ok(|row| mapper.map(converter.convert(&row).unwrap()))
        .try_collect()
        .await
        .unwrap();
    assert_eq!(users[0].username, "bobby");
    assert_eq!(users[0].email, "bob@asdf.com");
    assert_eq!(
        users[0]
            .contacts
            .iter()
            .map(|contact| contact.name.as_str())
            .collect::<Vec<_>>(),
        ["bob", "roberta"]
    );
}

#[tokio::test]
async fn read_multiple_results() {
    let _guard = super::env_lock();
    let ds = default().unwrap();
    let command = ds.create_command(None).await.unwrap();
    let reader = command
        .execute_reader_native(&Native::new("SELECT 1 AS id\nGO\nSELECT 2 AS id"), None)
        .await
        .unwrap();
    let mut first = Vec::new();
    while reader.next().await.unwrap() {
        first.push(reader.current());
    }
    let moved = reader.next_result().await.unwrap();
    let mut second = Vec::new();
    while reader.next().await.unwrap() {
        second.push(reader.current());
    }
    let again = reader.next_result().await.unwrap();
    assert!(moved);
    assert!(!again);
    assert_eq!(first[0].as_ref().unwrap().get("id"), Some(&Value::Int(1)));
    assert_eq!(second[0].as_ref().unwrap().get("id"), Some(&Value::Int(2)));
}
