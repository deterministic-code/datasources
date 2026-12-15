use crate::bind::{param_types, to_postgres};
use crate::connection::{map_err, PostgresConnection};
use crate::pg_value::PgValue;
use crate::reader::PostgresReader;
use crate::statement_renderer::PostgresStatementRenderer;
use async_trait::async_trait;
use chrono::{DateTime, NaiveDateTime, Utc};
use datasources::{
    parameters_to_map, split_statements, statement_parameters, ArrayReader, Command,
    CommandMiddleware, CommandMiddlewareHost, FirstResultReader, Native, Parameter,
    ParameterDirection, Reader, Response, Result, Statement, StatementTextRenderer, Value,
};
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::sync::Arc;
use tokio_postgres::types::ToSql;
use tokio_postgres::Row;
use uuid::Uuid;

struct PostgresExecuteResult {
    rows_affected: i64,
    result: Value,
}

pub struct PostgresCommand {
    host: CommandMiddlewareHost,
    connection: Arc<PostgresConnection>,
    statements: StatementTextRenderer,
}

impl PostgresCommand {
    pub fn new(connection: Arc<PostgresConnection>) -> Self {
        Self {
            host: CommandMiddlewareHost::new(),
            connection,
            statements: StatementTextRenderer::new(Some(Box::new(PostgresStatementRenderer)), None),
        }
    }

    async fn execute_sql(
        connection: &PostgresConnection,
        sql: &str,
        params: &HashMap<String, Value>,
    ) -> Result<PostgresExecuteResult> {
        let session = connection.session().await?;
        match execute_on(session.client()?, sql, params).await {
            Ok(executed) => Ok(executed),
            Err(error) => {
                let session = connection.retry(session, error).await?;
                execute_on(session.client()?, sql, params)
                    .await
                    .map_err(map_err)
            }
        }
    }

    async fn query_first(
        connection: &PostgresConnection,
        sql: &str,
        params: &HashMap<String, Value>,
    ) -> Result<Option<Row>> {
        let session = connection.session().await?;
        match query_first_on(session.client()?, sql, params).await {
            Ok(row) => Ok(row),
            Err(error) => {
                let session = connection.retry(session, error).await?;
                query_first_on(session.client()?, sql, params)
                    .await
                    .map_err(map_err)
            }
        }
    }
}

async fn execute_on(
    client: &tokio_postgres::Client,
    sql: &str,
    params: &HashMap<String, Value>,
) -> std::result::Result<PostgresExecuteResult, tokio_postgres::Error> {
    let mut rows_affected = 0;
    let mut result = Value::Null;
    for part in split_statements(sql) {
        let names = statement_parameters(&part);
        let used: HashMap<String, Value> = params
            .iter()
            .filter(|(name, _)| {
                names
                    .iter()
                    .any(|found| found == name.trim_start_matches(['$', '@', ':']))
            })
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        let (text, values) = to_postgres(&part, &used);
        let boxed: Vec<Box<dyn ToSql + Sync + Send>> = values.iter().map(box_value).collect();
        let refs: Vec<&(dyn ToSql + Sync)> = boxed.iter().map(|v| v.as_ref() as _).collect();
        let statement = crate::connection::prepared(client, &text, &param_types(&values)).await?;
        if statement.columns().is_empty() {
            rows_affected += client.execute(&statement, &refs).await? as i64;
        } else {
            let rows = client.query(&statement, &refs).await?;
            if let Some(row) = rows.first() {
                result = from_cell(row, 0);
            }
            rows_affected += rows.len() as i64;
        }
    }
    Ok(PostgresExecuteResult {
        rows_affected,
        result,
    })
}

async fn query_first_on(
    client: &tokio_postgres::Client,
    sql: &str,
    params: &HashMap<String, Value>,
) -> std::result::Result<Option<Row>, tokio_postgres::Error> {
    let (text, values) = to_postgres(sql, params);
    let boxed: Vec<Box<dyn ToSql + Sync + Send>> = values.iter().map(box_value).collect();
    let refs: Vec<&(dyn ToSql + Sync)> = boxed.iter().map(|v| v.as_ref() as _).collect();
    let statement = crate::connection::prepared(client, &text, &param_types(&values)).await?;
    let rows = client.query(&statement, &refs).await?;
    Ok(rows.into_iter().next())
}

#[async_trait]
impl Command for PostgresCommand {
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
                        PostgresReader::open(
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
                    let outputs = params.as_ref().is_some_and(|list| {
                        list.iter()
                            .any(|parameter| parameter.direction != ParameterDirection::Input)
                    });
                    if outputs {
                        let row = PostgresCommand::query_first(
                            &connection,
                            &sql,
                            &parameters_to_map(params.as_deref()),
                        )
                        .await?;
                        let record = row.as_ref().map(row_record);
                        let applied = params.map(|list| {
                            list.iter()
                                .map(|parameter| {
                                    let value = (parameter.direction != ParameterDirection::Input)
                                        .then(|| {
                                            record
                                                .as_ref()
                                                .and_then(|cells| cells.get(&parameter.name))
                                        })
                                        .flatten()
                                        .cloned();
                                    match value {
                                        Some(value) => Parameter {
                                            value,
                                            ..parameter.clone()
                                        },
                                        None => parameter.clone(),
                                    }
                                })
                                .collect()
                        });
                        return Ok((
                            Response::new(Value::Null, i64::from(row.is_some()), applied),
                            vec![],
                        ));
                    }
                    let map = parameters_to_map(params.as_deref());
                    let mut rows_affected = 0;
                    let mut result = Value::Null;
                    for part in split_statements(&sql) {
                        let names = statement_parameters(&part);
                        let used = map
                            .iter()
                            .filter(|(name, _)| {
                                names
                                    .iter()
                                    .any(|found| found == name.trim_start_matches(['$', '@', ':']))
                            })
                            .map(|(name, value)| (name.clone(), value.clone()))
                            .collect();
                        let executed =
                            PostgresCommand::execute_sql(&connection, &part, &used).await?;
                        rows_affected += executed.rows_affected;
                        if executed.result != Value::Null {
                            result = executed.result;
                        }
                    }
                    Ok((
                        Response::new(result, rows_affected, params.map(|list| list.to_vec())),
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
        self.execute_native(&Native::new(text), parameters).await
    }
}

pub(crate) fn box_value(value: &Value) -> Box<dyn ToSql + Sync + Send> {
    Box::new(PgValue(value.clone()))
}

fn from_cell(row: &Row, index: usize) -> Value {
    if let Ok(value) = row.try_get::<_, i64>(index) {
        return Value::Int(value);
    }
    if let Ok(value) = row.try_get::<_, i32>(index) {
        return Value::Int(value.into());
    }
    if let Ok(value) = row.try_get::<_, bool>(index) {
        return Value::Bool(value);
    }
    if let Ok(value) = row.try_get::<_, f64>(index) {
        return Value::Float(value);
    }
    if let Ok(value) = row.try_get::<_, Uuid>(index) {
        return Value::Uuid(value);
    }
    if let Ok(value) = row.try_get::<_, Option<Uuid>>(index) {
        return value.map(Value::Uuid).unwrap_or(Value::Null);
    }
    if let Ok(value) = row.try_get::<_, DateTime<Utc>>(index) {
        return Value::DateTime(value);
    }
    if let Ok(value) = row.try_get::<_, Option<DateTime<Utc>>>(index) {
        return value.map(Value::DateTime).unwrap_or(Value::Null);
    }
    if let Ok(value) = row.try_get::<_, NaiveDateTime>(index) {
        return Value::DateTime(value.and_utc());
    }
    if let Ok(value) = row.try_get::<_, Option<NaiveDateTime>>(index) {
        return value
            .map(|stamp| Value::DateTime(stamp.and_utc()))
            .unwrap_or(Value::Null);
    }
    if let Ok(value) = row.try_get::<_, Decimal>(index) {
        return Value::Decimal(value);
    }
    if let Ok(value) = row.try_get::<_, Option<Decimal>>(index) {
        return value.map(Value::Decimal).unwrap_or(Value::Null);
    }
    if let Ok(value) = row.try_get::<_, Vec<u8>>(index) {
        return Value::Binary(value);
    }
    if let Ok(value) = row.try_get::<_, serde_json::Value>(index) {
        return Value::Text(value.to_string());
    }
    if let Ok(value) = row.try_get::<_, String>(index) {
        return Value::Text(value);
    }
    if let Ok(value) = row.try_get::<_, Option<String>>(index) {
        return value.map(Value::Text).unwrap_or(Value::Null);
    }
    Value::Null
}

pub(crate) fn row_record(row: &Row) -> datasources::Row {
    let names = Arc::new(
        row.columns()
            .iter()
            .map(|column| column.name().to_string())
            .collect::<Vec<_>>(),
    );
    row_record_with_names(row, names)
}

pub(crate) fn row_record_with_names(row: &Row, names: Arc<Vec<String>>) -> datasources::Row {
    let cells = (0..names.len())
        .map(|index| from_cell(row, index))
        .collect();
    datasources::Row::from_shared_names(names, cells)
}
