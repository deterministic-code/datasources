use super::command::MysqlCommand;
use super::connection::MysqlConnection;
use datasources::{
    utc_iso_millis, Command, CommandMiddleware, Connection, ConsoleCommandMiddleware, Native,
    IsolationLevel, Parameter, Reader, Transaction, Value,
};
use datasources_code_generators::generate_sql;
use mysql_async::prelude::Queryable;
use mysql_async::Conn;
use serde::Deserialize;
use datasources_tests::specs_dir;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

#[derive(Deserialize)]
struct Spec {
    name: String,
    connections: Option<Vec<String>>,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    execute: Option<Op>,
    #[serde(rename = "executeReader")]
    execute_reader: Option<Op>,
    #[serde(rename = "startTransaction")]
    start_transaction: Option<Tx>,
    commit: Option<TxEnd>,
    abort: Option<TxEnd>,
    close: Option<serde_yaml::Value>,
}

#[derive(Deserialize)]
struct Tx {
    connection: Option<String>,
    isolation: Option<String>,
    #[serde(rename = "as")]
    alias: Option<String>,
}

#[derive(Deserialize)]
struct TxEnd {
    transaction: Option<String>,
}

#[derive(Deserialize)]
struct Op {
    sql: String,
    connection: Option<String>,
    parameters: Option<BTreeMap<String, serde_yaml::Value>>,
    open: Option<bool>,
    expect: Option<Expect>,
}

#[derive(Deserialize)]
struct Expect {
    #[serde(rename = "rowsAffected")]
    rows_affected: Option<i64>,
    result: Option<serde_yaml::Value>,
    rows: Option<serde_yaml::Value>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct DialectFile {
    #[serde(rename = "createUserTable")]
    create_user_table: String,
    #[serde(rename = "createUserTableVersioned")]
    create_user_table_versioned: String,
    #[serde(rename = "dirtyReadRows")]
    dirty_read_rows: serde_yaml::Value,
}

fn load_dialect() -> DialectFile {
    serde_yaml::from_str(
        &fs::read_to_string(specs_dir().join("dialects/mysql.yaml")).unwrap(),
    )
    .unwrap()
}

fn render_schema(name: &str) -> String {
    let renderer = datasources::StatementTextRenderer::new(
        Some(Box::new(crate::statement_renderer::MysqlStatementRenderer)),
        None,
    );
    datasources_tests::schema_tables(name, |id| id.to_string(), None)
        .iter()
        .map(|statement| renderer.render(statement))
        .collect::<Vec<_>>()
        .join("\nGO\n")
}

fn resolve_sql(sql: &str, dialect: &DialectFile) -> String {
    match sql.trim() {
        "createUserTable" => render_schema(&dialect.create_user_table),
        "createUserTableVersioned" => render_schema(&dialect.create_user_table_versioned),
        _ => sql.to_string(),
    }
}

fn resolve_rows(
    rows: Option<&serde_yaml::Value>,
    dialect: &DialectFile,
) -> Option<Vec<BTreeMap<String, serde_yaml::Value>>> {
    match rows {
        None => None,
        Some(serde_yaml::Value::String(name)) if name == "dirtyReadRows" => {
            serde_yaml::from_value(dialect.dirty_read_rows.clone()).ok()
        }
        Some(value) => serde_yaml::from_value(value.clone()).ok(),
    }
}

fn yaml_value(value: &serde_yaml::Value) -> Value {
    match value {
        serde_yaml::Value::Null => Value::Null,
        serde_yaml::Value::Bool(flag) => Value::Bool(*flag),
        serde_yaml::Value::Number(number) => number
            .as_i64()
            .map(Value::Int)
            .or_else(|| number.as_f64().map(Value::Float))
            .unwrap_or(Value::Null),
        serde_yaml::Value::String(text) => Value::Text(text.clone()),
        _ => Value::Text(format!("{value:?}")),
    }
}

fn params(map: &Option<BTreeMap<String, serde_yaml::Value>>) -> Vec<Parameter> {
    map.as_ref()
        .map(|items| {
            items
                .iter()
                .map(|(name, value)| Parameter::new(name.clone(), yaml_value(value)))
                .collect()
        })
        .unwrap_or_default()
}

fn iso_z(text: &str) -> Option<String> {
    match datasources::cell_converter(
        &super::converters::row_type_converters(),
        "String",
        "DateTime<Utc>",
    )
        .and_then(|converter| converter.convert(&Value::Text(text.into())).ok())
    {
        Some(Value::DateTime(date)) => {
            let iso = Value::iso_datetime(date);
            Some(
                iso.strip_suffix(".000Z")
                    .map(|prefix| format!("{prefix}Z"))
                    .unwrap_or(iso),
            )
        }
        _ => None,
    }
}

fn norm(value: &Value) -> serde_yaml::Value {
    match value {
        Value::Null => serde_yaml::Value::Null,
        Value::Bool(flag) => serde_yaml::Value::Bool(*flag),
        Value::Int(number) => serde_yaml::Value::Number((*number).into()),
        Value::Float(number) => serde_yaml::Value::Number(serde_yaml::Number::from(*number)),
        Value::Text(text) => serde_yaml::Value::String(iso_z(text).unwrap_or_else(|| text.clone())),
        Value::DateTime(date) => serde_yaml::Value::String(
            iso_z(&Value::iso_datetime(*date)).unwrap_or_else(|| value.wire_text()),
        ),
        other => serde_yaml::Value::String(other.wire_text()),
    }
}

async fn collect(reader: &dyn Reader) -> Vec<datasources::Row> {
    let mut rows = Vec::new();
    while reader.next().await.unwrap() {
        rows.push(reader.current().unwrap());
    }
    rows
}

fn replace_db(url: &str, name: &str) -> String {
    match url.rfind('/') {
        Some(index) if url[..index].contains("://") => {
            let prefix = &url[..=index];
            match url[index + 1..].find('?') {
                Some(q) => format!("{prefix}{name}{}", &url[index + 1 + q..]),
                None => format!("{prefix}{name}"),
            }
        }
        _ => url.to_string(),
    }
}

struct Session {
    conn: Arc<MysqlConnection>,
    command: MysqlCommand,
}

async fn run(path: &std::path::Path, dialect: &DialectFile, url: &str) {
    let spec: Spec = serde_yaml::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    let names = spec
        .connections
        .clone()
        .filter(|items| !items.is_empty())
        .unwrap_or_else(|| vec!["default".into()]);
    let logs = Arc::new(Mutex::new(Vec::<String>::new()));
    let middleware: Arc<dyn CommandMiddleware> = Arc::new(ConsoleCommandMiddleware::with_sink(
        {
            let logs = logs.clone();
            move |line| logs.lock().unwrap().push(line.to_string())
        },
        || utc_iso_millis(SystemTime::now()),
    ));
    let attach = |command: MysqlCommand| {
        command.add_middleware(middleware.clone());
        command
    };
    let mut sessions = HashMap::new();
    for name in &names {
        let conn = Arc::new(MysqlConnection::new(Some(url.to_string())));
        conn.open().await.unwrap();
        sessions.insert(
            name.clone(),
            Session {
                command: attach(MysqlCommand::new(conn.clone())),
                conn,
            },
        );
    }
    let mut txs: HashMap<String, Arc<dyn Transaction>> = HashMap::new();
    for step in &spec.steps {
        if step.close.is_some() {
            sessions[&names[0]].conn.close().await.unwrap();
            continue;
        }
        if let Some(start) = &step.start_transaction {
            let session = &sessions[start.connection.as_deref().unwrap_or(&names[0])];
            let isolation = start.isolation.as_deref().map(IsolationLevel::from_name);
            txs.insert(
                start.alias.clone().unwrap_or_else(|| "default".into()),
                session.conn.start_transaction(isolation).await.unwrap(),
            );
            continue;
        }
        if let Some(commit) = &step.commit {
            txs[commit.transaction.as_deref().unwrap_or("default")]
                .commit()
                .await
                .unwrap();
            continue;
        }
        if let Some(abort) = &step.abort {
            txs[abort.transaction.as_deref().unwrap_or("default")]
                .abort()
                .await
                .unwrap();
            continue;
        }
        let op = step
            .execute
            .as_ref()
            .or(step.execute_reader.as_ref())
            .unwrap_or_else(|| panic!("{}: empty step", spec.name));
        let sql = resolve_sql(&op.sql, dialect);
        let expected_rows = resolve_rows(op.expect.as_ref().and_then(|e| e.rows.as_ref()), dialect);
        let fresh;
        let target = if op.open == Some(false) {
            fresh = attach(MysqlCommand::new(Arc::new(MysqlConnection::new(None))));
            &fresh
        } else {
            &sessions[op.connection.as_deref().unwrap_or(&names[0])].command
        };
        let args = params(&op.parameters);
        let expected_error = op.expect.as_ref().and_then(|e| e.error.as_deref());
        if step.execute.is_some() {
            match target.execute_native(&Native::new(&sql), Some(&args)).await {
                Ok(response) => {
                    assert!(expected_error.is_none(), "{}", spec.name);
                    if let Some(rows) = op.expect.as_ref().and_then(|e| e.rows_affected) {
                        assert_eq!(response.rows_affected, rows, "{}", spec.name);
                    }
                    if let Some(result) = op.expect.as_ref().and_then(|e| e.result.as_ref()) {
                        assert_eq!(norm(&response.result), *result, "{}", spec.name);
                    }
                }
                Err(error) => {
                    let expected = expected_error.expect(&format!("{}: {error}", spec.name));
                    assert!(error.to_string().contains(expected), "{error}");
                }
            }
        } else {
            match target.execute_reader_native(&Native::new(&sql), Some(&args)).await {
                Ok(reader) => {
                    assert!(expected_error.is_none(), "{}", spec.name);
                    if let Some(expected) = expected_rows {
                        let actual = collect(reader.as_ref()).await;
                        assert_eq!(actual.len(), expected.len(), "{}", spec.name);
                        for (row, want) in actual.iter().zip(expected) {
                            for (key, value) in want {
                                assert_eq!(norm(row.get(&key).unwrap()), value, "{key}");
                            }
                        }
                    }
                }
                Err(error) => {
                    let expected = expected_error.expect(&format!("{}: {error}", spec.name));
                    assert!(error.to_string().contains(expected), "{error}");
                }
            }
        }
    }
}

#[tokio::test]
async fn shared_specs() {
    let base = std::env::var("MYSQL_URL").expect("MYSQL_URL");
    let dialect = load_dialect();
    for entry in fs::read_dir(specs_dir()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("yaml")
            || path.file_name().and_then(|name| name.to_str()) == Some("schemas.yaml")
        {
            continue;
        }
        let name = format!("ds_{}", uuid_name());
        let mut admin = Conn::from_url(base.clone()).await.unwrap();
        admin
            .query_drop(format!("CREATE DATABASE `{name}`"))
            .await
            .unwrap();
        drop(admin);
        let url = replace_db(&base, &name);
        run(&path, &dialect, &url).await;
        let mut admin = Conn::from_url(base.clone()).await.unwrap();
        admin
            .query_drop(format!("DROP DATABASE `{name}`"))
            .await
            .ok();
    }
}

fn uuid_name() -> String {
    format!(
        "{:x}",
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    )
}

async fn fill_output_parameter(command: &dyn Command) {
    use datasources::{ExecuteStoredProcedureStatement, Parameter};
    command
        .execute_native(
            &Native::new("CREATE PROCEDURE bump(IN start_n INT, OUT result INT) BEGIN SET result = start_n + 1; END"),
            None,
        )
        .await
        .unwrap();
    let parameters = [
        Parameter::new("start_n", 4_i64),
        Parameter::output("result"),
    ];
    let call = command
        .execute_statement(
            &ExecuteStoredProcedureStatement::new("bump", &parameters),
            Some(&parameters),
        )
        .await
        .unwrap();
    assert_eq!(
        call.parameters.as_ref().unwrap()[1].value,
        Value::Int(5)
    );
}

async fn call_procedure_returns_two_results(command: &dyn Command) {
    use datasources::ExecuteStoredProcedureStatement;
    command
        .execute_native(
            &Native::new("CREATE PROCEDURE two_ids() BEGIN SELECT 1 AS id; SELECT 2 AS id; END"),
            None,
        )
        .await
        .unwrap();
    let reader = command
        .execute_reader_statement(&ExecuteStoredProcedureStatement::new("two_ids", &[]), None)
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
    assert_eq!(moved, true);
    assert_eq!(again, false);
    assert_eq!(first[0].as_ref().unwrap().get("id"), Some(&Value::Int(1)));
    assert_eq!(second[0].as_ref().unwrap().get("id"), Some(&Value::Int(2)));
}

#[tokio::test]
async fn call_procedure_returns_two_results_from_mysql() {
    let base = std::env::var("MYSQL_URL").expect("MYSQL_URL");
    let name = format!("ds_{}", uuid_name());
    let mut admin = Conn::from_url(base.clone()).await.unwrap();
    admin
        .query_drop(format!("CREATE DATABASE `{name}`"))
        .await
        .unwrap();
    drop(admin);
    let url = replace_db(&base, &name);
    let conn = Arc::new(MysqlConnection::new(Some(url)));
    conn.open().await.unwrap();
    let command = MysqlCommand::new(conn);
    call_procedure_returns_two_results(&command).await;
    let mut admin = Conn::from_url(base).await.unwrap();
    admin
        .query_drop(format!("DROP DATABASE `{name}`"))
        .await
        .ok();
}

#[tokio::test]
async fn output_parameter() {
    let base = std::env::var("MYSQL_URL").expect("MYSQL_URL");
    let name = format!("ds_{}", uuid_name());
    let mut admin = Conn::from_url(base.clone()).await.unwrap();
    admin
        .query_drop(format!("CREATE DATABASE `{name}`"))
        .await
        .unwrap();
    drop(admin);
    let url = replace_db(&base, &name);
    let conn = Arc::new(MysqlConnection::new(Some(url)));
    conn.open().await.unwrap();
    let command = MysqlCommand::new(conn);
    fill_output_parameter(&command).await;
    let mut admin = Conn::from_url(base).await.unwrap();
    admin
        .query_drop(format!("DROP DATABASE `{name}`"))
        .await
        .ok();
}

#[tokio::test]
async fn return_statement_selects_scalar() {
    use datasources::ReturnStatement;
    let base = std::env::var("MYSQL_URL").expect("MYSQL_URL");
    let name = format!("ds_{}", uuid_name());
    let mut admin = Conn::from_url(base.clone()).await.unwrap();
    admin
        .query_drop(format!("CREATE DATABASE `{name}`"))
        .await
        .unwrap();
    drop(admin);
    let url = replace_db(&base, &name);
    let conn = Arc::new(MysqlConnection::new(Some(url)));
    conn.open().await.unwrap();
    let command = MysqlCommand::new(conn);
    command
        .execute_native(
            &Native::new("CREATE FUNCTION add_one(n INT) RETURNS INT DETERMINISTIC RETURN n + 1"),
            None,
        )
        .await
        .unwrap();
    let parameters = [Parameter::new("n", 4_i64)];
    let response = command
        .execute_statement(
            &ReturnStatement::new("add_one", &parameters),
            Some(&parameters),
        )
        .await
        .unwrap();
    assert_eq!(response.result, Value::Int(5));
    let mut admin = Conn::from_url(base).await.unwrap();
    admin
        .query_drop(format!("DROP DATABASE `{name}`"))
        .await
        .ok();
}

#[tokio::test]
async fn applies_fitted_names_from_generated_migrations() {
    let _ = datasources_code_generators::register_dialect("mysql", Arc::new(crate::MysqlDriver));
    let base = std::env::var("MYSQL_URL").expect("MYSQL_URL");
    let entity = "game_journey_setting_category_preference_option_value";
    let files = HashMap::from([
        (
            "types.yaml".into(),
            format!(
                r#"
types:
  - category_type:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
  - {entity}:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - created:
            type: datetime
        - updated:
            type: datetime
        - category_type_id:
            type: integer
            references: category_type.id
        - external_reference_code:
            type: string
"#
            ),
        ),
        (
            "datasource.yaml".into(),
            format!(
                r#"
includes:
  - types:
      filter: tag == "datasource_type"
types:
  - {entity}:
      indexes:
        - category_type_id:
            fields:
              - category_type_id
"#
            ),
        ),
    ]);
    let entries = generate_sql(&files, &HashMap::new(), &["mysql".into()]).unwrap();
    let up = entries
        .iter()
        .find(|e| e.filename.ends_with("mysql/migrations/0001_initial_up.sql"))
        .unwrap()
        .content
        .clone();
    let down = entries
        .iter()
        .find(|e| e.filename.ends_with("mysql/migrations/0001_initial_down.sql"))
        .unwrap()
        .content
        .clone();
    let name = format!("ds_{}", uuid_name());
    let mut admin = Conn::from_url(base.clone()).await.unwrap();
    admin
        .query_drop(format!("CREATE DATABASE `{name}`"))
        .await
        .unwrap();
    drop(admin);
    let url = replace_db(&base, &name);
    let conn = Arc::new(MysqlConnection::new(Some(url)));
    conn.open().await.unwrap();
    let command = MysqlCommand::new(conn);
    for batch in up.split("\nGO\n") {
        let text = batch.trim();
        if !text.is_empty() {
            command
                .execute_native(&Native::new(text), None)
                .await
                .unwrap();
        }
    }
    let reader = command
        .execute_reader_native(
            &Native::new(
                "SELECT CHAR_LENGTH(INDEX_NAME) AS n FROM information_schema.STATISTICS WHERE TABLE_SCHEMA = DATABASE()
UNION ALL
SELECT CHAR_LENGTH(CONSTRAINT_NAME) FROM information_schema.TABLE_CONSTRAINTS WHERE TABLE_SCHEMA = DATABASE()
UNION ALL
SELECT CHAR_LENGTH(TRIGGER_NAME) FROM information_schema.TRIGGERS WHERE TRIGGER_SCHEMA = DATABASE()",
            ),
            None,
        )
        .await
        .unwrap();
    for row in collect(reader.as_ref()).await {
        match row.get("n").expect("n") {
            Value::Int(v) => assert!(*v <= 64, "{v}"),
            other => {
                let parsed: i64 = other.wire_text().parse().expect("n");
                assert!(parsed <= 64, "{other:?}");
            }
        }
    }
    for batch in down.split("\nGO\n") {
        let text = batch.trim();
        if !text.is_empty() {
            command
                .execute_native(&Native::new(text), None)
                .await
                .unwrap();
        }
    }
    let mut admin = Conn::from_url(base).await.unwrap();
    admin
        .query_drop(format!("DROP DATABASE `{name}`"))
        .await
        .ok();
}
