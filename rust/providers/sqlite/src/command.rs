use crate::connection::{map_err, SqliteConnection};
use crate::converters;
use crate::statement_renderer::SqliteStatementRenderer;
use async_trait::async_trait;
use datasources::{
    parameters_to_map, ArrayReader, Command, CommandMiddleware, CommandMiddlewareHost,
    DatasourceError, FirstResultReader, Native, Parameter, Reader, Response, Result, split_statements,
    statement_parameters, Statement,
    RebuildTableStatement, StatementKind, StatementTextRenderer, Value,
};
use rusqlite::types::{ToSql, ValueRef};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

struct SqliteExecuteResult {
    rows_affected: i64,
    result: Value,
}

pub struct SqliteCommand {
    host: CommandMiddlewareHost,
    connection: Arc<SqliteConnection>,
    statements: StatementTextRenderer,
}

impl SqliteCommand {
    pub fn new(connection: Arc<SqliteConnection>) -> Self {
        Self::with_renderer(
            connection,
            StatementTextRenderer::new(Some(Box::new(SqliteStatementRenderer)), None),
        )
    }

    pub fn with_renderer(connection: Arc<SqliteConnection>, statements: StatementTextRenderer) -> Self {
        Self {
            host: CommandMiddlewareHost::new(),
            connection,
            statements,
        }
    }

    fn execute_sql(
        connection: &SqliteConnection,
        sql: &str,
        map: &HashMap<String, Value>,
    ) -> Result<SqliteExecuteResult> {
        let db = connection.db.lock().unwrap();
        let conn = db
            .as_ref()
            .ok_or_else(|| DatasourceError::message("Connection is not open"))?;
        let mut rows_affected = 0;
        let mut result = Value::Null;
        for part in split_statements(sql) {
            let names = statement_parameters(&part);
            let used: HashMap<String, Value> = map
                .iter()
                .filter(|(name, _)| {
                    names.iter().any(|found| found == name.trim_start_matches(['$', '@', ':']))
                })
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect();
            let (sql, values) = to_sqlite(&part, &used);
            let mut statement = conn.prepare(&sql).map_err(map_err)?;
            if statement.column_count() > 0 {
                {
                    let mut rows = statement
                        .query(rusqlite::params_from_iter(values.iter()))
                        .map_err(map_err)?;
                    if let Some(row) = rows.next().map_err(map_err)? {
                        result = from_sql(row.get_ref_unwrap(0));
                    }
                    while rows.next().map_err(map_err)?.is_some() {}
                }
                rows_affected += conn.changes() as i64;
            } else {
                rows_affected += statement
                    .execute(rusqlite::params_from_iter(values.iter()))
                    .map_err(map_err)? as i64;
            }
        }
        Ok(SqliteExecuteResult {
            rows_affected,
            result,
        })
    }
}

#[async_trait]
impl Command for SqliteCommand {
    fn connection(&self) -> Arc<dyn datasources::Connection> {
        Arc::clone(&self.connection) as Arc<dyn datasources::Connection>
    }

    fn add_middleware(&self, middleware: Arc<dyn CommandMiddleware>) {
        self.host.add_middleware(middleware);
    }

    fn schema(&self) -> Option<datasources::Schema> {
        self.host.schema()
    }

    fn set_schema(&self, schema: Option<datasources::Schema>) {
        self.host.set_schema(schema);
    }

    async fn execute_reader_native(
        &self,
        text: &Native,
        parameters: Option<&[Parameter]>,
    ) -> Result<Box<dyn Reader>> {
        let connection = self.connection.clone();
        let schema = self.schema();
        self.host
            .run(text.text(), parameters, move |sql, params| {
                let connection = connection.clone();
                let schema = schema.clone();
                async move {
                    if sql.trim().is_empty() {
                        return Ok((
                            Box::new(ArrayReader::new(vec![])) as Box<dyn Reader>,
                            vec![],
                        ));
                    }
                    connection.ensure_open()?;
                    let reader = crate::reader::SqliteReader::open(
                        &connection,
                        &sql,
                        &parameters_to_map(params.as_deref()),
                        false,
                        schema.as_ref(),
                    )?;
                    FirstResultReader::capture(Box::new(reader)).await
                }
            })
            .await
    }

    async fn execute_native(
        &self,
        text: &Native,
        parameters: Option<&[Parameter]>,
    ) -> Result<Response> {
        let connection = self.connection.clone();
        self.host
            .run(text.text(), parameters, move |sql, params| {
                let connection = connection.clone();
                async move {
                    if sql.trim().is_empty() {
                        return Ok((
                            Response::new(Value::Null, 0, params.map(|list| list.to_vec())),
                            vec![],
                        ));
                    }
                    connection.ensure_open()?;
                    let map = parameters_to_map(params.as_deref());
                    let executed = SqliteCommand::execute_sql(&connection, &sql, &map)?;
                    Ok((
                        Response::new(
                            executed.result,
                            executed.rows_affected,
                            params.map(|list| list.to_vec()),
                        ),
                        vec![],
                    ))
                }
            })
            .await
    }

    async fn execute_reader_statement(
        &self,
        statement: &dyn Statement,
        parameters: Option<&[Parameter]>,
    ) -> Result<Box<dyn Reader>> {
        let pooled = statement.kind() == StatementKind::Select;
        let text = self.statements.render(statement);
        let connection = self.connection.clone();
        let schema = self.schema();
        self.host
            .run(&text, parameters, move |sql, params| {
                let connection = connection.clone();
                let schema = schema.clone();
                async move {
                    if sql.trim().is_empty() {
                        return Ok((
                            Box::new(ArrayReader::new(vec![])) as Box<dyn Reader>,
                            vec![],
                        ));
                    }
                    connection.ensure_open()?;
                    let reader = crate::reader::SqliteReader::open(
                        &connection,
                        &sql,
                        &parameters_to_map(params.as_deref()),
                        pooled,
                        schema.as_ref(),
                    )?;
                    FirstResultReader::capture(Box::new(reader)).await
                }
            })
            .await
    }

    async fn execute_statement(
        &self,
        statement: &dyn Statement,
        parameters: Option<&[Parameter]>,
    ) -> Result<Response> {
        if self.reads_cell(statement) {
            return self.first_cell(statement, parameters).await;
        }
        let text = self.statements.render(statement);
        if statement.as_any().is::<RebuildTableStatement>() {
            return self.execute_rebuild(&text, parameters).await;
        }
        self.execute_native(&Native::new(text), parameters).await
    }
}

impl SqliteCommand {
    async fn execute_rebuild(
        &self,
        sql: &str,
        parameters: Option<&[Parameter]>,
    ) -> Result<Response> {
        let connection = self.connection.clone();
        let sql = sql.to_string();
        self.host
            .run(&sql, parameters, move |query, params| {
                let connection = connection.clone();
                async move {
                    if query.trim().is_empty() {
                        return Ok((
                            Response::new(Value::Null, 0, params.map(|list| list.to_vec())),
                            vec![],
                        ));
                    }
                    connection.ensure_open()?;
                    let map = parameters_to_map(params.as_deref());
                    let executed = SqliteCommand::execute_rebuild_sql(&connection, &query, &map)?;
                    Ok((
                        Response::new(
                            executed.result,
                            executed.rows_affected,
                            params.map(|list| list.to_vec()),
                        ),
                        vec![],
                    ))
                }
            })
            .await
    }

    fn execute_rebuild_sql(
        connection: &SqliteConnection,
        sql: &str,
        map: &HashMap<String, Value>,
    ) -> Result<SqliteExecuteResult> {
        let db = connection.db.lock().unwrap();
        let conn = db
            .as_ref()
            .ok_or_else(|| DatasourceError::message("Connection is not open"))?;
        let previous = pragma_value(conn, "PRAGMA foreign_keys")?;
        conn.execute_batch("PRAGMA foreign_keys = OFF")
            .map_err(map_err)?;
        conn.execute_batch("BEGIN").map_err(map_err)?;
        let result = (|| {
            let executed = execute_sql_on(conn, sql, map)?;
            if !foreign_keys_ok(conn)? || !integrity_ok(conn)? {
                return Err(DatasourceError::message(
                    "RebuildTableStatement failed integrity checks",
                ));
            }
            conn.execute_batch("COMMIT").map_err(map_err)?;
            Ok(executed)
        })();
        if result.is_err() {
            let _ = conn.execute_batch("ROLLBACK");
        }
        let restore = if previous == "0" {
            "PRAGMA foreign_keys = OFF"
        } else {
            "PRAGMA foreign_keys = ON"
        };
        conn.execute_batch(restore).map_err(map_err)?;
        result
    }
}

fn pragma_value(conn: &rusqlite::Connection, sql: &str) -> Result<String> {
    conn.query_row(sql, [], |row| row.get::<_, i64>(0))
        .map(|value| value.to_string())
        .or_else(|_| {
            conn.query_row(sql, [], |row| row.get::<_, String>(0))
                .map_err(map_err)
        })
}

fn foreign_keys_ok(conn: &rusqlite::Connection) -> Result<bool> {
    let mut statement = conn.prepare("PRAGMA foreign_key_check").map_err(map_err)?;
    let mut rows = statement.query([]).map_err(map_err)?;
    Ok(rows.next().map_err(map_err)?.is_none())
}

fn integrity_ok(conn: &rusqlite::Connection) -> Result<bool> {
    let value: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(map_err)?;
    Ok(value.eq_ignore_ascii_case("ok"))
}

fn execute_sql_on(
    conn: &rusqlite::Connection,
    sql: &str,
    map: &HashMap<String, Value>,
) -> Result<SqliteExecuteResult> {
    let mut rows_affected = 0;
    let mut result = Value::Null;
    for part in split_statements(sql) {
        let names = statement_parameters(&part);
        let used: HashMap<String, Value> = map
            .iter()
            .filter(|(name, _)| {
                names
                    .iter()
                    .any(|found| found == name.trim_start_matches(['$', '@', ':']))
            })
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        let (sql, values) = to_sqlite(&part, &used);
        let mut statement = conn.prepare(&sql).map_err(map_err)?;
        if statement.column_count() > 0 {
            {
                let mut rows = statement
                    .query(rusqlite::params_from_iter(values.iter()))
                    .map_err(map_err)?;
                if let Some(row) = rows.next().map_err(map_err)? {
                    result = from_sql(row.get_ref_unwrap(0));
                }
                while rows.next().map_err(map_err)?.is_some() {}
            }
            rows_affected += conn.changes() as i64;
        } else {
            rows_affected += statement
                .execute(rusqlite::params_from_iter(values.iter()))
                .map_err(map_err)? as i64;
        }
    }
    Ok(SqliteExecuteResult {
        rows_affected,
        result,
    })
}

const CACHE_LIMIT: usize = 256;

fn positional() -> &'static Mutex<HashMap<String, (String, Vec<String>)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (String, Vec<String>)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn rewrite_positional(sql: &str) -> (String, Vec<String>) {
    if let Ok(cache) = positional().lock() {
        if let Some(hit) = cache.get(sql) {
            return hit.clone();
        }
    }
    let mut names = Vec::<String>::new();
    let mut out = String::with_capacity(sql.len());
    let chars: Vec<char> = sql.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '$'
            && i + 1 < chars.len()
            && (chars[i + 1].is_ascii_alphabetic() || chars[i + 1] == '_')
        {
            i += 1;
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            names.push(chars[start..i].iter().collect());
            out.push('?');
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    let layout = (out, names);
    if let Ok(mut cache) = positional().lock() {
        if cache.len() >= CACHE_LIMIT {
            if let Some(key) = cache.keys().next().cloned() {
                cache.remove(&key);
            }
        }
        cache.insert(sql.to_string(), layout.clone());
    }
    layout
}

fn to_sqlite(sql: &str, params: &HashMap<String, Value>) -> (String, Vec<rusqlite::types::Value>) {
    let (out, names) = rewrite_positional(sql);
    let values = names
        .iter()
        .map(|name| {
            to_sql(
                params
                    .get(name)
                    .or_else(|| params.get(&format!("${name}")))
                    .unwrap_or(&Value::Null),
            )
        })
        .collect();
    (out, values)
}

fn named_key(name: &str) -> String {
    match name.chars().next() {
        Some('$' | '@' | ':') => name.to_string(),
        _ => format!("${name}"),
    }
}

fn to_sql(value: &Value) -> rusqlite::types::Value {
    match converters::reverse(value) {
        Value::Null => rusqlite::types::Value::Null,
        Value::Int(value) => rusqlite::types::Value::Integer(value),
        Value::Float(value) => rusqlite::types::Value::Real(value),
        Value::Text(value) => rusqlite::types::Value::Text(value),
        Value::Binary(value) => rusqlite::types::Value::Blob(value),
        other => rusqlite::types::Value::Text(other.wire_text()),
    }
}

pub(crate) fn from_sql(value: ValueRef<'_>) -> Value {
    match value {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(value) => Value::Int(value),
        ValueRef::Real(value) => Value::Float(value),
        ValueRef::Text(bytes) => Value::Text(String::from_utf8_lossy(bytes).into_owned()),
        ValueRef::Blob(bytes) => Value::Binary(bytes.to_vec()),
    }
}

pub(crate) fn bind_pairs(params: &HashMap<String, Value>) -> Vec<(String, rusqlite::types::Value)> {
    params
        .iter()
        .map(|(name, value)| (named_key(name), to_sql(value)))
        .collect()
}

pub(crate) fn as_params(pairs: &[(String, rusqlite::types::Value)]) -> Vec<(&str, &dyn ToSql)> {
    pairs
        .iter()
        .map(|(name, value)| (name.as_str(), value as &dyn ToSql))
        .collect()
}
