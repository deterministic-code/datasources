use crate::bulk_command::BulkCommand;
use crate::bulk_write_strategy::BulkWriteStrategy;
use crate::command::Command;
use crate::connection::Connection;
use crate::crud_repository::CRUDRepository;
use crate::crud_repository_builder::{write_statements, CRUDRepositoryBuilder};
use crate::crud_repository_options::CRUDRepositoryOptions;
use crate::crud_repository_statements::CRUDRepositoryStatements;
use crate::datasource_error::DatasourceError;
use crate::IWhere;
use crate::mappers::Mapper;
use crate::native::Native;
use crate::parameter::Parameter;
use crate::response::Response;
use crate::result::Result;
use crate::row::Row;
use crate::value::Value;
use crate::{
    BulkDeleteStatement, BulkInsertStatement, BulkUpdateRow, BulkUpdateStatement,
    DefaultStatementTextRenderer, Expression, Literal, Operator, Statement, Where,
};
use async_trait::async_trait;
use std::sync::{Arc, OnceLock, Weak};

const PARAMETER_BUDGET: usize = 8000;
const MAX_ROWS: usize = 250;

struct Inserted {
    table: String,
    fields: Vec<Parameter>,
}

struct Updated {
    table: String,
    fields: Vec<Parameter>,
    ids: Vec<Parameter>,
}

struct Deleted {
    table: String,
    ids: Vec<Parameter>,
}

#[derive(Default)]
pub struct BatchCommandIBulkWriteStrategy {
    repo: OnceLock<Weak<CRUDRepository>>,
    command: OnceLock<Arc<dyn Command>>,
    options: OnceLock<CRUDRepositoryOptions>,
    connection: OnceLock<Arc<dyn Connection>>,
    statements: OnceLock<CRUDRepositoryStatements>,
}

impl BatchCommandIBulkWriteStrategy {
    pub fn new() -> Self {
        Self::default()
    }

    fn repo(&self) -> Result<Arc<CRUDRepository>> {
        self.repo
            .get()
            .and_then(Weak::upgrade)
            .ok_or_else(|| DatasourceError::message("Repo required"))
    }

    fn command(&self) -> Result<Arc<dyn Command>> {
        self.command
            .get()
            .cloned()
            .ok_or_else(|| DatasourceError::message("Command required"))
    }

    fn options(&self) -> Result<&CRUDRepositoryOptions> {
        self.options
            .get()
            .ok_or_else(|| DatasourceError::message("Options required"))
    }

    fn connection(&self) -> Result<Arc<dyn Connection>> {
        self.connection
            .get()
            .cloned()
            .ok_or_else(|| DatasourceError::message("Connection required"))
    }

    fn statements(&self) -> Result<&CRUDRepositoryStatements> {
        if let Some(statements) = self.statements.get() {
            return Ok(statements);
        }
        let built = CRUDRepositoryBuilder::parts(self.connection()?, self.options()?.clone())?;
        let _ = self.statements.set(write_statements(&built.statements));
        self.statements
            .get()
            .ok_or_else(|| DatasourceError::message("Statements required"))
    }

    fn ids(&self) -> Result<&[String]> {
        Ok(&self.options()?.ids)
    }

    fn reverse(&self, item: &Row) -> Result<Row> {
        let options = self.options()?;
        let row = match &options.object_converter {
            Some(converter) => converter.reverse_convert(item)?,
            None => item.clone(),
        };
        match &options.row_converter {
            Some(converter) => converter.reverse_convert(&row),
            None => Ok(row),
        }
    }

    fn cell(&self, property: &str, value: &Value, fields_applied: bool) -> Result<Value> {
        if fields_applied {
            return Ok(value.clone());
        }
        match self
            .options()?
            .row_converter
            .as_ref()
            .and_then(|converter| converter.fields.get(property))
        {
            Some(field) => field.reverse_convert(value),
            None => Ok(value.clone()),
        }
    }

    fn fields(&self, record: &Row, include: impl Fn(&str, &Value) -> bool, omit_null: bool) -> Result<Vec<Parameter>> {
        let columns = self.statements()?.read_columns().to_vec();
        let mapped: Vec<String> = match &self.options()?.property_mappings {
            Some(map) => columns.iter().map(|name| map.map(name.clone())).collect(),
            None => Vec::new(),
        };
        let pairs: Vec<_> = record
            .iter()
            .filter(|(key, value)| {
                include(key, value)
                    && (columns.is_empty()
                        || columns.iter().any(|name| name == *key)
                        || mapped.iter().any(|name| name == *key))
                    && !(omit_null && matches!(value, Value::Null))
            })
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        pairs
            .into_iter()
            .map(|(name, value)| Ok(Parameter::new(name.clone(), self.cell(&name, &value, true)?)))
            .collect()
    }

    fn id_where(&self, record: &Row) -> Result<Where> {
        let children = self
            .ids()?
            .iter()
            .map(|col| {
                let value = record.get(col).ok_or_else(|| {
                    DatasourceError::message(format!("Missing Id value \"{col}\""))
                })?;
                Ok(Expression::from(Operator::equals(col.clone(), value.clone())))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Where::new(and_all(children)))
    }

    async fn mapped_insert(&self, item: &Row) -> Result<Inserted> {
        let mut record = item.clone();
        let repo = self.repo()?;
        repo.engine.lookup(&repo.readonly.read, &mut record).await?;
        let ids = self.ids()?.to_vec();
        let create = self.options()?.create_properties.clone();
        let extras = self.repo()?.write_sources();
        let fields = self.fields(
            &record,
            |key, value| {
                extras.contains(key)
                    || (listed(&create, key, true)
                        && (!ids.iter().any(|id| id == key) || assigned(value)))
            },
            true,
        )?;
        let statement = self.statements()?.insert(&fields);
        Ok(Inserted {
            table: statement.table().to_string(),
            fields: statement.fields().to_vec(),
        })
    }

    fn mapped_update(&self, item: &Row) -> Result<Updated> {
        let record = self.reverse(item)?;
        let ids = self.ids()?.to_vec();
        let update = self.options()?.update_properties.clone();
        let fields = self.fields(
            &record,
            |key, _| listed(&update, key, !ids.iter().any(|id| id == key)),
            false,
        )?;
        if fields.is_empty() {
            return Err(DatasourceError::message(
                "Update requires at least one non-Id field",
            ));
        }
        let clause = self.id_where(&record)?;
        let statement = self.statements()?.update(&fields, &clause, &|name, value| {
            self.cell(name, value, true)
        })?;
        Ok(Updated {
            table: statement.table().to_string(),
            fields: statement.fields().to_vec(),
            ids: statement
                .where_clause()
                .map(|clause| clause.parameters())
                .unwrap_or_default(),
        })
    }

    fn mapped_delete(&self, item: &Row) -> Result<Deleted> {
        let record = self.reverse(item)?;
        let clause = self.id_where(&record)?;
        let statement = self.statements()?.delete(&clause, &|name, value| {
            self.cell(name, value, true)
        })?;
        Ok(Deleted {
            table: statement.table().to_string(),
            ids: statement
                .where_clause()
                .map(|clause| clause.parameters())
                .unwrap_or_default(),
        })
    }

    fn update_command(&self, item: &Row, by_where: Option<&dyn IWhere>) -> Result<BulkCommand> {
        let record = self.reverse(item)?;
        let ids = self.ids()?.to_vec();
        let update = self.options()?.update_properties.clone();
        let fields = self.fields(
            &record,
            |key, _| listed(&update, key, !ids.iter().any(|id| id == key)),
            false,
        )?;
        if fields.is_empty() {
            return Err(DatasourceError::message(
                "Update requires at least one non-Id field",
            ));
        }
        let owned;
        let clause: &dyn IWhere = match by_where {
            Some(clause) => clause,
            None => {
                owned = self.id_where(&record)?;
                &owned
            }
        };
        let applied = by_where.is_none();
        let statement = self.statements()?.update(&fields, clause, &|name, value| {
            self.cell(name, value, applied)
        })?;
        Ok(BulkCommand {
            text: DefaultStatementTextRenderer::instance().render(&statement),
            parameters: statement.parameters(),
        })
    }

    fn delete_command(&self, item: &Row, by_where: Option<&dyn IWhere>) -> Result<BulkCommand> {
        let record = self.reverse(item)?;
        let owned;
        let clause: &dyn IWhere = match by_where {
            Some(clause) => clause,
            None => {
                owned = self.id_where(&record)?;
                &owned
            }
        };
        let applied = by_where.is_none();
        let statement = self.statements()?.delete(clause, &|name, value| {
            self.cell(name, value, applied)
        })?;
        let parameters = statement
            .where_clause()
            .map(|clause| clause.parameters())
            .unwrap_or_default();
        let rendered = DefaultStatementTextRenderer::instance().render(&statement);
        let parameters = if parameters.is_empty() && rendered.contains('$') {
            self.fields(&record, |_, _| true, true)?
        } else {
            parameters
        };
        Ok(BulkCommand {
            text: rendered,
            parameters,
        })
    }

    async fn execute(&self, statement: &dyn Statement, parameters: Vec<Parameter>) -> Result<Response> {
        self.command()?
            .execute_statement(statement, Some(&parameters))
            .await
    }

    async fn chunked<T, F, Fut>(&self, rows: &[T], width: usize, write: F) -> Result<Response>
    where
        F: Fn(&[T]) -> Fut,
        Fut: std::future::Future<Output = Result<Response>>,
    {
        let size = (PARAMETER_BUDGET / width.max(1)).max(1).min(MAX_ROWS);
        let mut rows_affected = 0;
        for chunk in rows.chunks(size) {
            rows_affected += write(chunk).await?.rows_affected;
        }
        Ok(Response::new(Value::Null, rows_affected, None))
    }

    async fn send_each(&self, commands: Vec<BulkCommand>) -> Result<Response> {
        let mut rows_affected = 0;
        for command in commands {
            rows_affected += self
                .command()?
                .execute_native(&Native::new(command.text), Some(&command.parameters))
                .await?
                .rows_affected;
        }
        Ok(Response::new(Value::Null, rows_affected, None))
    }

    fn columns_of(&self, first: &[Parameter]) -> Result<Vec<String>> {
        let mut present: Vec<String> = first.iter().map(|field| field.name.clone()).collect();
        present.sort();
        present.dedup();
        let schema = self.statements()?.read_columns();
        if schema.is_empty() {
            return Ok(present);
        }
        let map = self.options()?.property_mappings.clone();
        let sql = |name: &str| match &map {
            Some(mapper) => mapper.map(name.to_string()),
            None => name.to_string(),
        };
        let mut ordered = Vec::new();
        for name in schema {
            let column = sql(name);
            if present.iter().any(|field| field == &column) && !ordered.iter().any(|seen| seen == &column) {
                ordered.push(column);
            }
        }
        if ordered.is_empty() {
            return Ok(present);
        }
        let leftover: Vec<String> = present
            .into_iter()
            .filter(|name| !ordered.iter().any(|column| column == name))
            .collect();
        ordered.extend(leftover);
        Ok(ordered)
    }

    async fn write_creates(&self, items: &mut [Row]) -> Result<Response> {
        if items.is_empty() {
            return Ok(Response::new(Value::Null, 0, None));
        }
        let mut rows = Vec::with_capacity(items.len());
        for item in items.iter() {
            rows.push(self.mapped_insert(item).await?);
        }
        let columns = self.columns_of(&rows[0].fields)?;
        let table = rows[0].table.clone();
        let ids = self.ids()?.to_vec();
        let needs_id = ids.len() == 1 && !columns.iter().any(|column| column == &ids[0]);
        let size = (PARAMETER_BUDGET / columns.len().max(1)).max(1).min(MAX_ROWS);
        let mut rows_affected = 0;
        let mut at = 0;
        while at < rows.len() {
            let end = (at + size).min(rows.len());
            let chunk = &rows[at..end];
            let fields = chunk.iter().map(|row| row.fields.clone()).collect::<Vec<_>>();
            let statement = if needs_id {
                BulkInsertStatement::new(&table, &columns, fields).returning(
                    self.statements()?
                        .select_inserted_id(&ids[0])
                        .column
                        .clone(),
                )
            } else {
                BulkInsertStatement::new(&table, &columns, fields)
            };
            let parameters = statement.parameters();
            if !needs_id {
                rows_affected += self.execute(&statement, parameters).await?.rows_affected;
                at = end;
                continue;
            }
            let reader = self
                .command()?
                .execute_reader_statement(&statement, Some(&parameters))
                .await?;
            let mut index = 0;
            while reader.next().await? {
                if let Some(row) = reader.take_current() {
                    if let Some((_, value)) = row.iter().next() {
                        crate::enrichment_fields::set_cell_on_row(
                            &mut items[at + index],
                            &ids[0],
                            value.clone(),
                        );
                    }
                    index += 1;
                }
            }
            rows_affected += i64::try_from(chunk.len()).unwrap_or(0);
            at = end;
        }
        Ok(Response::new(Value::Null, rows_affected, None))
    }

    async fn write_updates(&self, items: &[Row]) -> Result<Response> {
        if items.is_empty() {
            return Ok(Response::new(Value::Null, 0, None));
        }
        let rows = items
            .iter()
            .map(|item| self.mapped_update(item))
            .collect::<Result<Vec<_>>>()?;
        let set = self.columns_of(&rows[0].fields)?;
        let ids = self.columns_of(&rows[0].ids)?;
        let table = rows[0].table.clone();
        self.chunked(&rows, set.len() + ids.len(), |chunk| {
            let table = table.clone();
            let set = set.clone();
            let ids = ids.clone();
            let updated = chunk
                .iter()
                .map(|row| BulkUpdateRow {
                    fields: row.fields.clone(),
                    ids: row.ids.clone(),
                })
                .collect::<Vec<_>>();
            async move {
                let statement = BulkUpdateStatement::new(&table, &set, &ids, updated);
                let parameters = statement.parameters();
                self.execute(&statement, parameters).await
            }
        })
        .await
    }

    async fn write_deletes(&self, items: &[Row]) -> Result<Response> {
        if items.is_empty() {
            return Ok(Response::new(Value::Null, 0, None));
        }
        let rows = items
            .iter()
            .map(|item| self.mapped_delete(item))
            .collect::<Result<Vec<_>>>()?;
        let ids = self.columns_of(&rows[0].ids)?;
        let table = rows[0].table.clone();
        self.chunked(&rows, ids.len(), |chunk| {
            let table = table.clone();
            let ids = ids.clone();
            let deleted = chunk.iter().map(|row| row.ids.clone()).collect::<Vec<_>>();
            async move {
                let statement = BulkDeleteStatement::new(&table, &ids, deleted);
                let parameters = statement.parameters();
                self.execute(&statement, parameters).await
            }
        })
        .await
    }
}

#[async_trait]
impl BulkWriteStrategy for BatchCommandIBulkWriteStrategy {
    fn set_repo(&self, repo: Arc<CRUDRepository>) {
        let _ = self.repo.set(Arc::downgrade(&repo));
    }

    fn attach(
        &self,
        command: Arc<dyn Command>,
        options: CRUDRepositoryOptions,
        connection: Arc<dyn Connection>,
    ) {
        let _ = self.command.set(command);
        let _ = self.options.set(options);
        let _ = self.connection.set(connection);
    }

    fn persist_children(&self) -> bool {
        true
    }

    async fn create(&self, items: &mut [Row]) -> Result<Response> {
        self.write_creates(items).await
    }

    async fn update(&self, items: &[Row], by_where: Option<&dyn IWhere>) -> Result<Response> {
        match by_where {
            Some(_) => {
                let commands = items
                    .iter()
                    .map(|item| self.update_command(item, by_where))
                    .collect::<Result<Vec<_>>>()?;
                self.send_each(commands).await
            }
            None => self.write_updates(items).await,
        }
    }

    async fn delete(&self, items: &[Row], by_where: Option<&dyn IWhere>) -> Result<Response> {
        match by_where {
            Some(_) => {
                let commands = items
                    .iter()
                    .map(|item| self.delete_command(item, by_where))
                    .collect::<Result<Vec<_>>>()?;
                self.send_each(commands).await
            }
            None => self.write_deletes(items).await,
        }
    }
}

fn listed(list: &Option<Vec<String>>, key: &str, fallback: bool) -> bool {
    match list {
        Some(names) => names.iter().any(|name| name == key),
        None => fallback,
    }
}

fn assigned(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Text(text) => !text.is_empty(),
        Value::Int(0) => false,
        _ => true,
    }
}

fn and_all(parts: Vec<Expression>) -> Expression {
    parts
        .into_iter()
        .reduce(|left, right| Operator::and(left, right).into())
        .unwrap_or_else(|| {
            Operator::Equals {
                left: Box::new(Expression::Literal(Literal::new(1_i64))),
                right: Box::new(Expression::Literal(Literal::new(1_i64))),
            }
            .into()
        })
}


