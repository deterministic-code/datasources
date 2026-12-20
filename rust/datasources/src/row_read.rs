use crate::built_repository::BuiltRepository;
use crate::command::Command;
use crate::command_middleware::CommandMiddleware;
use crate::connection::Connection;
use crate::converters::{MetaDataRowTypeConverter, RowTypeConverter, TypeConverter};
use crate::datasource_error::DatasourceError;
use crate::enrichment_selection::EnrichmentSelection;
use crate::mappers::{IdentityMapper, Mapper};
use crate::mocks::MockConnection;
use crate::parameter::Parameter;
use crate::reader::Reader;
use crate::readonly_repository_statements::ReadonlyRepositoryStatements;
use crate::result::Result;
use crate::row::Row;
use crate::row_children::{match_children, payload_names, ChildSpec};
use crate::schema::Schema;
use crate::shared_items::SharedItems;
use crate::statement::{Statement, StatementKind};
use crate::statement_mappers::StatementMappers;
use crate::value::Value;
use crate::IWhere;
use crate::SelectStatement;
use futures_core::Stream;
use futures_util::stream::try_unfold;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub(crate) struct RenamePlan {
    ready: bool,
    identity: bool,
    keys: Vec<String>,
    names: Arc<Vec<String>>,
}

pub(crate) enum ReadRun {
    Start,
    Buffered(std::vec::IntoIter<Row>),
    Source {
        reader: Box<dyn Reader>,
        mappers: StatementMappers,
        plan: RenamePlan,
    },
}

#[derive(Clone, Copy)]
pub(crate) enum ReadQuery<'a> {
    All,
    Statement(&'a dyn Statement),
    Where(&'a dyn IWhere),
}

impl<'a> ReadQuery<'a> {
    pub(crate) fn statement(query: Option<&'a dyn Statement>) -> Self {
        query.map(Self::Statement).unwrap_or(Self::All)
    }

    pub(crate) fn clause(clause: &'a dyn IWhere) -> Self {
        Self::Where(clause)
    }

    fn memory_where(self) -> Option<&'a dyn IWhere> {
        match self {
            Self::Where(clause) => Some(clause),
            Self::Statement(statement) => statement.predicate(),
            Self::All => None,
        }
    }
}

/// Queries and child matching, compiled once. It does not know about a record type.
pub(crate) struct RowRead {
    pub(crate) connection: Arc<dyn Connection>,
    middlewares: Vec<Arc<dyn CommandMiddleware>>,
    middleware_slot: Arc<Mutex<Vec<Arc<dyn CommandMiddleware>>>>,
    pub(crate) row_converter: Option<RowTypeConverter>,
    pub(crate) object_converter: Box<dyn TypeConverter<Row, Row> + Send + Sync>,
    entity_mapper: Arc<dyn Mapper<String, String> + Send + Sync>,
    property_mappings: Arc<dyn Mapper<String, String> + Send + Sync>,
    statement_mappers: StatementMappers,
    readonly_statements: ReadonlyRepositoryStatements,
    memory: Option<Arc<SharedItems>>,
    pub(crate) schema: Schema,
    children: Mutex<Vec<ChildSpec>>,
}

impl RowRead {
    pub(crate) fn from_built(built: BuiltRepository) -> Self {
        Self {
            connection: built.connection,
            middlewares: Vec::new(),
            middleware_slot: Arc::new(Mutex::new(Vec::new())),
            row_converter: built.row_converter,
            object_converter: built.object_converter,
            entity_mapper: Arc::clone(&built.entity_mapper),
            property_mappings: Arc::clone(&built.property_mappings),
            statement_mappers: StatementMappers::new(built.entity_mapper, built.property_mappings),
            readonly_statements: built.statements,
            memory: None,
            schema: built.schema,
            children: Mutex::new(Vec::new()),
        }
    }

    pub(crate) fn memory(items: Vec<Row>) -> Self {
        let entity: Arc<dyn Mapper<String, String> + Send + Sync> =
            Arc::new(IdentityMapper::<String>::new());
        let property: Arc<dyn Mapper<String, String> + Send + Sync> =
            Arc::new(IdentityMapper::<String>::new());
        Self {
            connection: MockConnection::new(),
            middlewares: Vec::new(),
            middleware_slot: Arc::new(Mutex::new(Vec::new())),
            row_converter: None,
            object_converter: Box::new(MetaDataRowTypeConverter::new()),
            entity_mapper: Arc::clone(&entity),
            property_mappings: Arc::clone(&property),
            statement_mappers: StatementMappers::new(Arc::clone(&entity), Arc::clone(&property)),
            readonly_statements: ReadonlyRepositoryStatements::new(
                "",
                Vec::new(),
                StatementMappers::new(entity, property),
            ),
            memory: Some(SharedItems::new(items)),
            schema: Schema::default(),
            children: Mutex::new(Vec::new()),
        }
    }

    pub(crate) fn push_middleware(&self, middleware: Arc<dyn CommandMiddleware>) {
        self.middleware_slot
            .lock()
            .expect("middleware")
            .push(middleware);
    }

    pub(crate) fn add_child(&self, spec: ChildSpec) {
        self.children.lock().expect("children").push(spec);
    }

    pub(crate) fn has_children(&self) -> bool {
        !self.children.lock().expect("children").is_empty()
    }

    pub(crate) fn payload_names(&self, selection: Option<&EnrichmentSelection>) -> Vec<String> {
        payload_names(&self.children.lock().expect("children"), selection)
    }

    pub(crate) fn memory_items(&self) -> Option<&Arc<SharedItems>> {
        self.memory.as_ref()
    }

    pub(crate) fn command(&self) -> Arc<dyn Command> {
        let command = self.connection.create_command();
        let extra = self.middleware_slot.lock().expect("middleware").clone();
        let middlewares: Vec<_> = self.middlewares.iter().cloned().chain(extra).collect();
        for middleware in &middlewares {
            command.add_middleware(middleware.clone());
        }
        command.set_schema(Some(Schema::new(
            self.schema
                .columns
                .iter()
                .flat_map(|(name, column)| {
                    [
                        (name.clone(), column.clone()),
                        (
                            Mapper::map(self.property_mappings.as_ref(), name.clone()),
                            column.clone(),
                        ),
                    ]
                })
                .collect(),
        )));
        command
    }

    pub(crate) fn convert(&self, item: Row) -> Result<Row> {
        self.convert_renamed(item, None)
    }

    pub(crate) fn reverse_convert(&self, item: &Row) -> Result<Row> {
        let row = self.object_converter.reverse_convert(item)?;
        match &self.row_converter {
            Some(converter) => converter.reverse_convert(&row),
            None => Ok(row),
        }
    }

    pub(crate) fn column(&self, property: &str) -> String {
        self.statement_mappers.column(property)
    }

    pub(crate) fn cell(
        &self,
        property: &str,
        value: &Value,
        fields_applied: bool,
    ) -> Result<Value> {
        self.cell_with(property, value, fields_applied, None)
    }

    fn cell_with(
        &self,
        property: &str,
        value: &Value,
        fields_applied: bool,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> Result<Value> {
        let rows = options
            .and_then(|opts| opts.row_converter.as_ref())
            .or(self.row_converter.as_ref());
        match rows {
            Some(converter) if !fields_applied => converter.reverse_cell(property, value),
            _ => Ok(value.clone()),
        }
    }

    fn mappers(
        &self,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> StatementMappers {
        match options {
            Some(opts) if opts.entity_mapper.is_some() || opts.property_mappings.is_some() => {
                StatementMappers::new(
                    opts.entity_mapper
                        .clone()
                        .unwrap_or_else(|| Arc::clone(&self.entity_mapper)),
                    opts.property_mappings
                        .clone()
                        .unwrap_or_else(|| Arc::clone(&self.property_mappings)),
                )
            }
            _ => self.statement_mappers.clone(),
        }
    }

    fn objects<'a>(
        &'a self,
        options: Option<&'a crate::ReadonlyRepositoryMappingOptions>,
    ) -> &'a dyn TypeConverter<Row, Row> {
        options
            .and_then(|opts| opts.object_converter.as_deref())
            .unwrap_or(self.object_converter.as_ref())
    }

    fn rows<'a>(
        &'a self,
        options: Option<&'a crate::ReadonlyRepositoryMappingOptions>,
    ) -> Option<&'a RowTypeConverter> {
        options
            .and_then(|opts| opts.row_converter.as_ref())
            .or(self.row_converter.as_ref())
    }

    #[inline(never)]
    pub(crate) async fn read_tracked(
        &self,
        query: ReadQuery<'_>,
        parameters: Option<&[Parameter]>,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> Result<Vec<(Row, Option<Row>)>> {
        self.read_items(query, parameters, options).await
    }

    async fn read_items(
        &self,
        query: ReadQuery<'_>,
        parameters: Option<&[Parameter]>,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> Result<Vec<(Row, Option<Row>)>> {
        let mappers = self.mappers(options);
        let sources = self
            .fetch_renamed(query, parameters, &mappers, options)
            .await?;
        if self.memory.is_some() {
            return Ok(sources
                .into_iter()
                .map(|row| {
                    let source = row.clone();
                    (row, Some(source))
                })
                .collect());
        }
        let mut pairs = Vec::new();
        for renamed in sources {
            let converted = match self.rows(options) {
                Some(converter) => converter.convert_owned(renamed)?,
                None => renamed,
            };
            let item = self.objects(options).convert_owned(converted.clone())?;
            pairs.push((item, Some(converted)));
        }
        Ok(pairs)
    }

    async fn fetch_renamed(
        &self,
        query: ReadQuery<'_>,
        parameters: Option<&[Parameter]>,
        mappers: &StatementMappers,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> Result<Vec<Row>> {
        if let Some(memory) = &self.memory {
            return Ok(memory.filter(query.memory_where()));
        }
        let reader = self.reader_for(query, parameters, mappers, options).await?;
        self.rows_from(reader, mappers).await
    }

    async fn ensure_open(&self) -> Result<()> {
        if self.connection.is_open() {
            return Ok(());
        }
        self.connection.open().await
    }

    async fn reader_for(
        &self,
        query: ReadQuery<'_>,
        parameters: Option<&[Parameter]>,
        mappers: &StatementMappers,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> Result<Box<dyn Reader>> {
        self.ensure_open().await?;
        if let ReadQuery::Where(where_clause) = query {
            let (statement, params) = self.stored_query(where_clause, mappers, options)?;
            return self
                .command()
                .execute_reader_statement(&statement, Some(parameters.unwrap_or(&params)))
                .await;
        }
        let statement = match query {
            ReadQuery::Statement(statement) => Some(statement),
            _ => None,
        };
        match statement {
            Some(statement) if statement.kind() == StatementKind::Procedure => {
                let stored = statement
                    .as_any()
                    .downcast_ref::<crate::statements::ExecuteStoredProcedureStatement>();
                let from_statement =
                    stored.map(crate::statements::ExecuteStoredProcedureStatement::parameters);
                self.command()
                    .execute_reader_statement(
                        statement,
                        Some(parameters.or(from_statement).unwrap_or(&[])),
                    )
                    .await
            }
            Some(statement) => match statement.as_any().downcast_ref::<SelectStatement>() {
                Some(select) if !select.table.is_empty() => {
                    let mapped = mappers.apply_select(select, &|name, cell| {
                        self.cell_with(name, cell, false, options)
                    })?;
                    let params = parameters.map(|items| items.to_vec()).unwrap_or_else(|| {
                        mapped
                            .predicate()
                            .map(|predicate| predicate.parameters())
                            .unwrap_or_default()
                    });
                    self.command()
                        .execute_reader_statement(&mapped, Some(&params))
                        .await
                }
                _ => {
                    let params = parameters.map(|items| items.to_vec()).unwrap_or_else(|| {
                        statement
                            .predicate()
                            .map(|predicate| predicate.parameters())
                            .unwrap_or_default()
                    });
                    self.command()
                        .execute_reader_statement(statement, Some(&params))
                        .await
                }
            },
            None => {
                let statement =
                    self.own(self.readonly_statements.select(None), mappers, options)?;
                self.command()
                    .execute_reader_statement(&statement, Some(parameters.unwrap_or(&[])))
                    .await
            }
        }
    }

    async fn rows_from(
        &self,
        reader: Box<dyn Reader>,
        mappers: &StatementMappers,
    ) -> Result<Vec<Row>> {
        let mut rows = Vec::new();
        let mut plan = RenamePlan::default();
        while reader.next().await? {
            let row = reader
                .take_current()
                .ok_or_else(|| DatasourceError::message("Reader current must be a row"))?;
            rows.push(self.column_to_property_name(row, mappers, &mut plan));
        }
        Ok(rows)
    }

    fn convert_renamed(
        &self,
        renamed: Row,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> Result<Row> {
        if self.memory.is_some() {
            return Ok(renamed);
        }
        let cells = match self.rows(options) {
            Some(converter) => converter.convert_owned(renamed)?,
            None => renamed,
        };
        self.objects(options).convert_owned(cells)
    }

    fn convert_objects(
        &self,
        renamed: Row,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> Result<Row> {
        if self.memory.is_some() {
            return Ok(renamed);
        }
        self.objects(options).convert_owned(renamed)
    }

    async fn next_source(
        &self,
        reader: Box<dyn Reader>,
        mappers: StatementMappers,
        mut plan: RenamePlan,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<(Row, ReadRun)>> {
        if !reader.next().await? {
            return Ok(None);
        }
        let current = reader
            .take_current()
            .ok_or_else(|| DatasourceError::message("Reader current must be a row"))?;
        self.plan_names(&current, &mappers, &mut plan);
        let renamed = match self.rows(options) {
            Some(converter) => {
                converter.convert_named(current, Arc::clone(&plan.names), plan.identity)?
            }
            None if plan.identity => current,
            None => remap_names(current, Arc::clone(&plan.names)),
        };
        let item = self.convert_objects(renamed, options)?;
        Ok(Some((item, ReadRun::Source { reader, mappers, plan })))
    }

    #[inline(never)]
    pub(crate) async fn match_tracked(
        &self,
        mut parents: Vec<Row>,
        sources: &[Option<Row>],
        selection: Option<&EnrichmentSelection>,
    ) -> Result<Vec<Row>> {
        let specs = self.children.lock().expect("children").clone();
        match_children(&specs, &mut parents, Some(sources), selection).await?;
        Ok(parents)
    }

    fn plan_names(&self, row: &Row, mappers: &StatementMappers, plan: &mut RenamePlan) {
        if plan.ready && same_keys(row, &plan.keys) {
            return;
        }
        plan.ready = true;
        plan.keys = row.keys().cloned().collect();
        plan.identity = plan.keys.iter().all(|key| mappers.property(key) == *key);
        plan.names = Arc::new(
            plan.keys
                .iter()
                .map(|key| {
                    if plan.identity {
                        key.clone()
                    } else {
                        mappers.property(key)
                    }
                })
                .collect(),
        );
    }

    fn column_to_property_name(
        &self,
        row: Row,
        mappers: &StatementMappers,
        plan: &mut RenamePlan,
    ) -> Row {
        self.plan_names(&row, mappers, plan);
        if plan.identity {
            row
        } else {
            remap_names(row, Arc::clone(&plan.names))
        }
    }

    fn own(
        &self,
        select: SelectStatement,
        mappers: &StatementMappers,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> Result<SelectStatement> {
        match select.table.is_empty() {
            true => Ok(select),
            false => mappers.apply_select(&select, &|name, cell| {
                self.cell_with(name, cell, false, options)
            }),
        }
    }

    fn stored_query(
        &self,
        where_clause: &dyn IWhere,
        mappers: &StatementMappers,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> Result<(SelectStatement, Vec<Parameter>)> {
        let mapped = self.own(
            self.readonly_statements.select(Some(where_clause)),
            mappers,
            options,
        )?;
        let params = mapped
            .predicate()
            .map(|clause| clause.parameters())
            .unwrap_or_default();
        Ok((mapped, params))
    }

    #[inline(never)]
    pub(crate) fn read_rows<'a>(
        &'a self,
        query: ReadQuery<'a>,
        parameters: Option<&'a [Parameter]>,
        options: Option<&'a crate::ReadonlyRepositoryMappingOptions>,
        buffered: bool,
    ) -> Pin<Box<dyn Stream<Item = Result<Row>> + Send + 'a>> {
        Box::pin(try_unfold(ReadRun::Start, move |run| async move {
            match run {
                ReadRun::Start => {
                    if buffered {
                        let items: Vec<Row> = self
                            .read_tracked(query, parameters, options)
                            .await?
                            .into_iter()
                            .map(|(item, _)| item)
                            .collect();
                        return next_buffered(items);
                    }
                    if let Some(memory) = &self.memory {
                        let items = memory
                            .filter(query.memory_where())
                            .into_iter()
                            .map(|row| self.convert_renamed(row, options))
                            .collect::<Result<Vec<_>>>()?;
                        return next_buffered(items);
                    }
                    let mappers = self.mappers(options);
                    let reader = self
                        .reader_for(query, parameters, &mappers, options)
                        .await?;
                    self.next_source(reader, mappers, RenamePlan::default(), options).await
                }
                ReadRun::Buffered(items) => next_buffered_iter(items),
                ReadRun::Source {
                    reader,
                    mappers,
                    plan,
                } => self.next_source(reader, mappers, plan, options).await,
            }
        }))
    }
}

fn next_buffered(items: Vec<Row>) -> Result<Option<(Row, ReadRun)>> {
    next_buffered_iter(items.into_iter())
}

fn next_buffered_iter(mut items: std::vec::IntoIter<Row>) -> Result<Option<(Row, ReadRun)>> {
    Ok(items.next().map(|row| (row, ReadRun::Buffered(items))))
}

fn same_keys(row: &Row, keys: &[String]) -> bool {
    row.len() == keys.len() && row.keys().zip(keys).all(|(left, right)| left == right)
}

fn remap_names(row: Row, names: Arc<Vec<String>>) -> Row {
    Row::from_shared_names(names, row.into_values().collect())
}
