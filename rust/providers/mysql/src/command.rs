use crate::connection::{map_err, MysqlConnection};
use crate::converters;
use crate::reader::MysqlReader;
use crate::statement_renderer::MysqlStatementRenderer;
use crate::MysqlDriver;
use async_trait::async_trait;
use datasources::{
    parameters_to_map, split_statements, statement_parameters, ArrayReader, Command,
    CommandMiddleware, CommandMiddlewareHost, FirstResultReader, Native, Parameter,
    ParameterDirection, Reader, Response, Result, Statement, StatementTextRenderer, Value,
};
use futures_core::Stream;
use mysql_async::prelude::Queryable;
use mysql_async::{Params, Row, Value as MysqlValue};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;

struct MysqlExecuteResult {
    rows_affected: i64,
    result: Value,
}

pub struct MysqlCommand {
    host: CommandMiddlewareHost,
    connection: Arc<MysqlConnection>,
    statements: StatementTextRenderer,
}

impl MysqlCommand {
    pub fn new(connection: Arc<MysqlConnection>) -> Self {
        Self {
            host: CommandMiddlewareHost::new(),
            connection,
            statements: StatementTextRenderer::new(Some(Box::new(MysqlStatementRenderer)), None),
        }
    }

    async fn execute_sql(
        connection: &MysqlConnection,
        sql: &str,
        parameters: Option<&[Parameter]>,
    ) -> Result<MysqlExecuteResult> {
        let mapped = parameters_to_map(parameters);
        let mut slot = connection.lock_conn().await?;
        match execute_on(MysqlConnection::conn_mut(&mut slot)?, sql, &mapped).await {
            Ok(executed) => Ok(executed),
            Err(error) => {
                if !connection.try_reconnect(&mut slot, &error).await? {
                    return Err(map_err(error));
                }
                execute_on(MysqlConnection::conn_mut(&mut slot)?, sql, &mapped)
                    .await
                    .map_err(map_err)
            }
        }
    }
}

#[async_trait]
impl Command for MysqlCommand {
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
        self.host
            .run(text.text(), parameters, move |sql, params| {
                let connection = connection.clone();
                async move {
                    if sql.trim().is_empty() {
                        return Ok((
                            Box::new(ArrayReader::new(vec![])) as Box<dyn Reader>,
                            vec![],
                        ));
                    }
                    connection.ensure_open()?;
                    let statements = split_statements(&sql);
                    if statements.is_empty() {
                        return Ok((
                            Box::new(ArrayReader::new(vec![])) as Box<dyn Reader>,
                            vec![],
                        ));
                    }
                    FirstResultReader::capture(Box::new(
                        MysqlReader::open(
                            &connection,
                            statements,
                            parameters_to_map(params.as_deref()),
                        )
                        .await?,
                    ))
                    .await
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
                    let executed =
                        MysqlCommand::execute_sql(&connection, &sql, params.as_deref()).await?;
                    let response = Response::new(
                        executed.result,
                        executed.rows_affected,
                        params.map(|list| list.to_vec()),
                    );
                    let logged = logged_response(&response);
                    Ok((response, logged))
                }
            })
            .await
    }

    async fn execute_reader_statement(
        &self,
        statement: &dyn Statement,
        parameters: Option<&[Parameter]>,
    ) -> Result<Box<dyn Reader>> {
        let text = self.statements.render(statement);
        self.execute_reader_native(&Native::new(text), parameters)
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
        if parameters.is_some_and(|list| {
            list.iter()
                .any(|parameter| parameter.direction != ParameterDirection::Input)
        }) {
            return self.execute_procedure(&text, parameters).await;
        }
        self.execute_native(&Native::new(text), parameters).await
    }
}

impl MysqlCommand {
    async fn execute_procedure(
        &self,
        sql: &str,
        parameters: Option<&[Parameter]>,
    ) -> Result<Response> {
        let connection = self.connection.clone();
        let sql = sql.to_string();
        self.host
            .run(&sql, parameters, move |sql, params| {
                let connection = connection.clone();
                async move {
                    connection.ensure_open()?;
                    let response =
                        MysqlCommand::run_procedure(&connection, &sql, params.as_deref()).await?;
                    let logged = logged_response(&response);
                    Ok((response, logged))
                }
            })
            .await
    }

    async fn run_procedure(
        connection: &MysqlConnection,
        sql: &str,
        params: Option<&[Parameter]>,
    ) -> Result<Response> {
        let mut slot = connection.lock_conn().await?;
        match procedure_on(MysqlConnection::conn_mut(&mut slot)?, sql, params).await {
            Ok(response) => Ok(response),
            Err(error) => {
                if !connection.try_reconnect(&mut slot, &error).await? {
                    return Err(map_err(error));
                }
                procedure_on(MysqlConnection::conn_mut(&mut slot)?, sql, params)
                    .await
                    .map_err(map_err)
            }
        }
    }
}

async fn execute_on(
    conn: &mut mysql_async::Conn,
    sql: &str,
    mapped: &HashMap<String, Value>,
) -> std::result::Result<MysqlExecuteResult, mysql_async::Error> {
    let mut rows_affected = 0;
    let mut result = Value::Null;
    for part in split_statements(sql) {
        let names = statement_parameters(&part);
        let used = mapped
            .iter()
            .filter(|(name, _)| {
                names
                    .iter()
                    .any(|found| found == name.trim_start_matches(['$', '@', ':']))
            })
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        let sql = MysqlDriver::placeholders(&part);
        result = match conn.exec_iter(sql.as_str(), named_params(&used)).await {
            Ok(query) => last_cell(query, result).await?,
            Err(error) if cannot_prepare(&error) => {
                last_cell(conn.query_iter(sql).await?, result).await?
            }
            Err(error) => return Err(error),
        };
        rows_affected += conn.affected_rows() as i64;
    }
    Ok(MysqlExecuteResult {
        rows_affected,
        result,
    })
}

async fn procedure_on(
    conn: &mut mysql_async::Conn,
    sql: &str,
    params: Option<&[Parameter]>,
) -> std::result::Result<Response, mysql_async::Error> {
    let list = params.unwrap_or(&[]);
    for parameter in list {
        if parameter.direction == ParameterDirection::Input
            || parameter.direction == ParameterDirection::InputOutput
        {
            let mut one = HashMap::new();
            one.insert("value".into(), parameter.value.clone());
            conn.exec_drop(
                format!("SET @{} = :value", parameter.name),
                named_params(&one),
            )
            .await?;
        }
    }
    conn.query_drop(session_vars(&MysqlDriver::placeholders(sql)))
        .await?;
    let outs: Vec<_> = list
        .iter()
        .filter(|parameter| parameter.direction != ParameterDirection::Input)
        .collect();
    if outs.is_empty() {
        return Ok(Response::new(
            Value::Null,
            0,
            params.map(|list| list.to_vec()),
        ));
    }
    let select = format!(
        "SELECT {}",
        outs.iter()
            .map(|parameter| format!("@{} AS `{}`", parameter.name, parameter.name))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let row: Option<mysql_async::Row> = conn.query_first(select).await?;
    let record = row.map(row_record);
    let applied = list
        .iter()
        .map(|parameter| {
            if parameter.direction == ParameterDirection::Input {
                parameter.clone()
            } else {
                let value = record
                    .as_ref()
                    .and_then(|cells| cells.get(&parameter.name))
                    .cloned()
                    .unwrap_or(Value::Null);
                Parameter {
                    value,
                    ..parameter.clone()
                }
            }
        })
        .collect();
    Ok(Response::new(Value::Null, 0, Some(applied)))
}

fn session_vars(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len());
    let chars: Vec<char> = sql.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == ':'
            && i + 1 < chars.len()
            && (chars[i + 1].is_ascii_alphabetic() || chars[i + 1] == '_')
        {
            out.push('@');
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                out.push(chars[i]);
                i += 1;
            }
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn logged_response(response: &Response) -> Vec<datasources::Row> {
    vec![[
        (
            "result".into(),
            match &response.result {
                Value::Null => Value::Text("null".into()),
                other => other.clone(),
            },
        ),
        ("rowsAffected".into(), Value::Int(response.rows_affected)),
    ]
    .into_iter()
    .collect()]
}

fn to_mysql_value(value: &Value) -> MysqlValue {
    match converters::reverse(value) {
        Value::Null => MysqlValue::NULL,
        Value::Int(value) => MysqlValue::Int(value),
        Value::Float(value) => MysqlValue::Double(value),
        Value::Text(value) => MysqlValue::Bytes(value.into_bytes()),
        Value::Binary(value) => MysqlValue::Bytes(value),
        other => MysqlValue::Bytes(other.wire_text().into_bytes()),
    }
}

fn from_mysql_value(value: MysqlValue) -> Value {
    match value {
        MysqlValue::NULL => Value::Null,
        MysqlValue::Int(value) => Value::Int(value),
        MysqlValue::UInt(value) => Value::Int(value as i64),
        MysqlValue::Float(value) => Value::Float(value as f64),
        MysqlValue::Double(value) => Value::Float(value),
        MysqlValue::Bytes(bytes) => Value::Text(String::from_utf8_lossy(&bytes).into_owned()),
        MysqlValue::Date(year, month, day, hour, min, sec, micros) => {
            converters::DateTimeConverter::from_ymd_hms_micro(
                year, month, day, hour, min, sec, micros,
            )
        }
        MysqlValue::Time(..) => Value::Text(format!("{value:?}")),
    }
}

pub(crate) fn named_params(params: &HashMap<String, Value>) -> Params {
    if params.is_empty() {
        return Params::Empty;
    }
    let owned: Vec<(String, MysqlValue)> = params
        .iter()
        .map(|(name, value)| {
            (
                name.trim_start_matches(['$', '@', ':'])
                    .to_ascii_lowercase(),
                to_mysql_value(value),
            )
        })
        .collect();
    Params::from(
        owned
            .iter()
            .map(|(name, value)| (name.as_str(), value.clone()))
            .collect::<Vec<_>>(),
    )
}

pub(crate) fn row_record(row: Row) -> datasources::Row {
    let columns = row.columns_ref().to_vec();
    let mut record = datasources::Row::new();
    for (index, column) in columns.iter().enumerate() {
        let value = row.as_ref(index).cloned().unwrap_or(MysqlValue::NULL);
        record.insert(column.name_str().into_owned(), from_mysql_value(value));
    }
    record
}

fn cannot_prepare(error: &mysql_async::Error) -> bool {
    matches!(error, mysql_async::Error::Server(server) if server.code == 1295)
}

async fn last_cell<P>(
    mut query: mysql_async::QueryResult<'_, '_, P>,
    mut result: Value,
) -> std::result::Result<Value, mysql_async::Error>
where
    P: mysql_async::prelude::Protocol + Unpin,
{
    while let Some(mut stream) = query.stream::<Row>().await? {
        let columns = stream.columns_ref().len();
        while let Some(row) = pull(Pin::new(&mut stream)).await? {
            if columns > 0 {
                let value = row.as_ref(0).cloned().unwrap_or(MysqlValue::NULL);
                result = from_mysql_value(value);
            }
        }
    }
    Ok(result)
}

async fn pull<S, T, E>(mut stream: Pin<&mut S>) -> std::result::Result<Option<T>, E>
where
    S: Stream<Item = std::result::Result<T, E>> + Unpin + ?Sized,
{
    std::future::poll_fn(|cx| stream.as_mut().poll_next(cx))
        .await
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_cells_are_text() {
        let value = from_mysql_value(MysqlValue::Bytes(b"10.50000000000000".to_vec()));
        assert_eq!(value, Value::Text("10.50000000000000".into()));
        let text = from_mysql_value(MysqlValue::Bytes(b"ada".to_vec()));
        assert_eq!(text, Value::Text("ada".into()));
    }
}
