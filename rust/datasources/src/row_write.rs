use crate::crud_repository_statements::CRUDRepositoryStatements;
use crate::crud_write_options::CRUDWriteOptions;
use crate::datasource_error::DatasourceError;
use crate::i_unit_of_work::IUnitOfWork;
use crate::id_key::IdKey;
use crate::parameter::Parameter;
use crate::response::Response;
use crate::result::Result;
use crate::row::Row;
use crate::row_persist::{
    destinations, lookup_row, mapped_sources, persist_names, persist_rows, sources, CreateKind, PersistSpec,
};
use crate::row_read::RowRead;
use crate::row_source::RowWriter;
use crate::unit_of_work_transaction::UnitOfWorkTransaction;
use crate::value::Value;
use crate::write_mode::WriteMode;
use crate::{Expression, Literal, Operator, Where};
use crate::IWhere;
use futures_util::TryStreamExt;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

pub(crate) struct RowWrite {
    ids: Vec<String>,
    create_properties: Option<Vec<String>>,
    update_properties: Option<Vec<String>>,
    crud_statements: CRUDRepositoryStatements,
    require_one_row: bool,
    persist: Mutex<Vec<PersistSpec>>,
    pub(crate) create_kind: CreateKind,
    pub(crate) skip_unloaded: bool,
    pub(crate) use_transaction: bool,
    pub(crate) engine_persist: bool,
    pub(crate) graph_link: Option<Arc<dyn RowWriter>>,
}

impl RowWrite {
    pub(crate) fn new(
        ids: Vec<String>,
        create_properties: Option<Vec<String>>,
        update_properties: Option<Vec<String>>,
        crud_statements: CRUDRepositoryStatements,
        require_one_row: bool,
    ) -> Self {
        Self {
            ids,
            create_properties,
            update_properties,
            crud_statements,
            require_one_row,
            persist: Mutex::new(Vec::new()),
            create_kind: CreateKind::Default,
            skip_unloaded: false,
            use_transaction: false,
            engine_persist: true,
            graph_link: None,
        }
    }

    pub(crate) fn add_persist(&self, spec: PersistSpec) {
        self.persist.lock().expect("persist").push(spec);
    }

    pub(crate) fn persist_names(&self) -> Vec<String> {
        persist_names(&self.persist.lock().expect("persist"))
    }

    pub(crate) fn enriched(&self) -> bool {
        !self.persist.lock().expect("persist").is_empty()
    }

    pub(crate) fn write_sources<T: crate::entity::Entity>(&self, read: &RowRead<T>) -> HashSet<String> {
        sources(&self.persist.lock().expect("persist"), |name| read.column(name))
    }

    pub(crate) fn destination(&self, name: &str) -> bool {
        destinations(&self.persist.lock().expect("persist"), name)
    }

    pub(crate) fn ids(&self) -> &[String] {
        &self.ids
    }

    pub(crate) fn require_one(&self, options: Option<&CRUDWriteOptions>) -> bool {
        options.map(|opts| opts.require_one_row).unwrap_or(false) || self.require_one_row
    }

    #[inline(never)]
    pub(crate) async fn create<T: crate::entity::Entity>(&self, read: &RowRead<T>, mut row: Row) -> Result<Row> {
        let tx = self.open_tx(read, self.use_transaction).await?;
        let result = self.create_body(read, &mut row).await;
        self.close_tx(tx, result.is_ok()).await?;
        result
    }

    #[inline(never)]
    pub(crate) async fn update<T: crate::entity::Entity>(
        &self,
        read: &RowRead<T>,
        mut row: Row,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response> {
        let require_one = self.require_one(options);
        let tx = self.open_tx(read, self.use_transaction).await?;
        let result = self.update_body(read, &mut row, by_where, require_one).await;
        self.close_tx(tx, result.is_ok()).await?;
        result
    }

    #[inline(never)]
    pub(crate) async fn delete<T: crate::entity::Entity>(
        &self,
        read: &RowRead<T>,
        mut row: Row,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response> {
        let require_one = self.require_one(options);
        let tx = self
            .open_tx(read, self.use_transaction || (require_one && self.enriched()))
            .await?;
        let result = self.delete_body(read, &mut row, by_where, require_one).await;
        self.close_tx(tx, result.is_ok()).await?;
        result
    }

    #[inline(never)]
    pub(crate) async fn read_row_by_id<T: crate::entity::Entity>(&self, read: &RowRead<T>, id: &dyn IdKey) -> Result<Option<Row>> {
        if let Some(memory) = read.memory_items() {
            let mut row = memory.by_id(id)?;
            if self.enriched() {
                if let Some(item) = row.take() {
                    return Ok(Some(item));
                }
            }
            return Ok(row);
        }
        let record = self.id_record(id)?;
        let clause = self.id_where(&record)?;
        let query = crate::row_read::ReadQuery::clause(&clause);
        let mut rows = read.read_rows(query, None, None, false);
        rows.try_next().await
    }

    async fn create_body<T: crate::entity::Entity>(&self, read: &RowRead<T>, row: &mut Row) -> Result<Row> {
        self.lookup(read, row).await?;
        let created = self.insert_parent(read, row).await?;
        if self.engine_persist && self.enriched() {
            let mut parents = vec![created.clone()];
            self.persist(read, &mut parents, WriteMode::Create).await?;
            let id = self.id_value(&created);
            if self.ids.len() == 1 && !matches!(id, Value::Null) {
                if let Some(row) = self.read_row_by_id(read, &id).await? {
                    return Ok(row);
                }
            }
            return Ok(parents.into_iter().next().unwrap_or(created));
        }
        Ok(created)
    }

    async fn update_body<T: crate::entity::Entity>(
        &self,
        read: &RowRead<T>,
        row: &mut Row,
        by_where: Option<&dyn IWhere>,
        require_one: bool,
    ) -> Result<Response> {
        self.lookup(read, row).await?;
        let response = self.save(read, row, by_where).await?;
        if require_one {
            ensure_one_row("Update", &response)?;
        }
        if self.engine_persist && self.enriched() {
            self.persist(read, std::slice::from_mut(row), WriteMode::Update).await?;
        }
        Ok(response)
    }

    async fn delete_body<T: crate::entity::Entity>(
        &self,
        read: &RowRead<T>,
        row: &mut Row,
        by_where: Option<&dyn IWhere>,
        require_one: bool,
    ) -> Result<Response> {
        if self.engine_persist && self.enriched() {
            self.persist(read, std::slice::from_mut(row), WriteMode::Delete).await?;
        }
        let stored = match &read.row_converter {
            Some(converter) => converter.reverse_convert(row)?,
            None => row.clone(),
        };
        let response = self.remove(read, &stored, by_where).await?;
        if require_one {
            ensure_one_row("Delete", &response)?;
        }
        Ok(response)
    }

    async fn persist<T: crate::entity::Entity>(&self, read: &RowRead<T>, parents: &mut [Row], mode: WriteMode) -> Result<()> {
        let _ = read;
        let specs = self.persist.lock().expect("persist").clone();
        persist_rows(
            &specs,
            parents,
            mode,
            self.create_kind,
            self.skip_unloaded,
            self.graph_link.as_deref(),
        )
        .await
    }

    pub(crate) async fn lookup<T: crate::entity::Entity>(&self, read: &RowRead<T>, row: &mut Row) -> Result<()> {
        let specs = self.persist.lock().expect("persist").clone();
        let columns = mapped_sources(&specs, |name| read.column(name));
        let mut record = row.clone();
        lookup_row(&specs, row, &mut record, &read.schema, &columns).await?;
        for (source, _) in &columns {
            if let Some(value) = record.get(source).cloned() {
                row.insert(source.clone(), value);
            }
        }
        Ok(())
    }

    async fn insert_parent<T: crate::entity::Entity>(&self, read: &RowRead<T>, item: &mut Row) -> Result<Row> {
        if let Some(memory) = read.memory_items().cloned() {
            let mut stored = self.without_enrichment(item);
            let created = memory.insert(&mut stored);
            if let [column] = self.ids.as_slice() {
                if let Some(id) = created.get(column).filter(|id| **id != Value::Null) {
                    item.insert(column.clone(), id.clone());
                }
            }
            return Ok(item.clone());
        }
        let stored = item.clone();
        self.execute_insert(read, &stored, item).await?;
        Ok(item.clone())
    }

    async fn execute_insert<T: crate::entity::Entity>(&self, read: &RowRead<T>, stored: &Row, target: &mut Row) -> Result<Response> {
        let record = read.reverse_row(stored)?;
        let fields = self.insert_params(read, &record)?;
        let needs_id = self.ids.len() == 1 && !fields.iter().any(|field| field.name == self.ids[0]);
        let statement = if needs_id {
            let column = self.crud_statements.select_inserted_id(&self.ids[0]).column;
            self.crud_statements.insert(&fields).returning(column)
        } else {
            self.crud_statements.insert(&fields)
        };
        let response = read
            .command()
            .execute_statement(&statement, Some(statement.fields()))
            .await?;
        if needs_id {
            let column = self.ids[0].clone();
            let row = [(column.clone(), response.result.clone())].into_iter().collect();
            self.write_inserted_id(read, target, row)?;
        }
        Ok(response)
    }

    fn write_inserted_id<T: crate::entity::Entity>(&self, read: &RowRead<T>, item: &mut Row, row: Row) -> Result<()> {
        let column = self.ids[0].clone();
        let mapped = read.convert_row(row)?;
        if let Some(value) = mapped.get(&column).filter(|value| **value != Value::Null) {
            item.insert(column, value.clone());
        }
        Ok(())
    }

    async fn save<T: crate::entity::Entity>(&self, read: &RowRead<T>, item: &Row, by_where: Option<&dyn IWhere>) -> Result<Response> {
        if read.memory_items().is_some() {
            let stored = self.without_enrichment(item);
            return Ok(read.memory_items().expect("memory").save(&stored));
        }
        let record = read.reverse_row(item)?;
        let fields = self.params(read, &record, false)?;
        self.distinct_columns(read, &fields)?;
        if fields.is_empty() {
            return Err(DatasourceError::message("Update requires at least one non-Id field"));
        }
        let owned;
        let predicate: &dyn IWhere = match by_where {
            Some(clause) => clause,
            None => {
                owned = self.id_where(&record)?;
                &owned
            }
        };
        let applied = by_where.is_none();
        let statement = self.crud_statements.update(&fields, predicate, &|name, value| {
            read.cell(name, value, applied)
        })?;
        let parameters = statement.parameters();
        read.command()
            .execute_statement(&statement, Some(&parameters))
            .await
    }

    async fn remove<T: crate::entity::Entity>(&self, read: &RowRead<T>, item: &Row, by_where: Option<&dyn IWhere>) -> Result<Response> {
        if let Some(memory) = read.memory_items() {
            return Ok(memory.remove(item, by_where));
        }
        let record = read.reverse_row(item)?;
        let owned;
        let predicate: &dyn IWhere = match by_where {
            Some(clause) => clause,
            None => {
                owned = self.id_where(&record)?;
                &owned
            }
        };
        let applied = by_where.is_none();
        let statement = self.crud_statements.delete(predicate, &|name, value| {
            read.cell(name, value, applied)
        })?;
        let mut parameters = statement
            .where_clause()
            .map(|clause| clause.parameters())
            .unwrap_or_default();
        if parameters.is_empty()
            && crate::DefaultStatementTextRenderer::instance()
                .render(&statement)
                .contains('$')
        {
            parameters = self.params(read, &record, true)?;
        }
        read.command()
            .execute_statement(&statement, Some(&parameters))
            .await
    }

    fn params<T: crate::entity::Entity>(&self, read: &RowRead<T>, record: &Row, include_ids: bool) -> Result<Vec<Parameter>> {
        self.fields(
            read,
            record,
            |key, _| {
                let fallback = include_ids || !self.ids.iter().any(|id| id == key);
                if include_ids {
                    fallback
                } else {
                    listed(&self.update_properties, key, fallback)
                }
            },
            include_ids,
        )
    }

    fn insert_params<T: crate::entity::Entity>(&self, read: &RowRead<T>, record: &Row) -> Result<Vec<Parameter>> {
        let extras = self.write_sources(read);
        let fields = self.fields(
            read,
            record,
            |key, value| {
                extras.contains(key)
                    || (listed(&self.create_properties, key, true)
                        && (!self.ids.iter().any(|id| id == key) || assigned(value)))
            },
            true,
        )?;
        self.distinct_columns(read, &fields)?;
        Ok(fields)
    }

    fn distinct_columns<T: crate::entity::Entity>(&self, read: &RowRead<T>, fields: &[Parameter]) -> Result<()> {
        let mut seen = HashSet::new();
        for field in fields {
            let column = read.column(&field.name);
            if !seen.insert(column.clone()) {
                return Err(DatasourceError::message(format!(
                    "Column \"{column}\" is specified more than once"
                )));
            }
        }
        Ok(())
    }

    fn fields<T: crate::entity::Entity>(
        &self,
        read: &RowRead<T>,
        record: &Row,
        include: impl Fn(&str, &Value) -> bool,
        omit_null: bool,
    ) -> Result<Vec<Parameter>> {
        let columns = self.crud_statements.read_columns();
        let extras = self.write_sources(read);
        let mut pairs: Vec<_> = record
            .iter()
            .filter(|(key, value)| {
                !(omit_null && matches!(value, Value::Null))
                    && (extras.contains(*key)
                        || include(key, value)
                            && (columns.is_empty()
                                || columns
                                    .iter()
                                    .any(|name| name == *key || read.column(name) == **key))
                            && !self.destination(key))
            })
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        pairs.sort_by(|left, right| left.0.cmp(&right.0));
        pairs
            .into_iter()
            .map(|(name, value)| Ok(Parameter::new(name.clone(), read.cell(&name, &value, true)?)))
            .collect()
    }

    fn id_where(&self, record: &Row) -> Result<Where> {
        let children = self
            .ids
            .iter()
            .map(|col| {
                let value = record
                    .get(col)
                    .ok_or_else(|| DatasourceError::message(format!("Missing Id value \"{col}\"")))?;
                Ok(Expression::from(Operator::equals(col.clone(), value.clone())))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Where::new(and_all(children)))
    }

    fn id_record(&self, id: &dyn IdKey) -> Result<Row> {
        if self.ids.is_empty() {
            return Err(DatasourceError::message("ReadSingleById requires an Id column"));
        }
        match (id.as_value(), id.as_row()) {
            (Some(value), _) if self.ids.len() == 1 => {
                let mut row = Row::new();
                row.insert(self.ids[0].clone(), value.clone());
                Ok(row)
            }
            (Some(_), _) => Err(DatasourceError::message(
                "Composite id requires a row keyed by each Id column",
            )),
            (_, Some(row)) => Ok(row.clone()),
            _ => Err(DatasourceError::message("ReadSingleById requires an Id column")),
        }
    }

    fn id_value(&self, item: &Row) -> Value {
        if self.ids.len() != 1 {
            return Value::Null;
        }
        item.get(&self.ids[0]).cloned().unwrap_or(Value::Null)
    }

    fn without_enrichment(&self, item: &Row) -> Row {
        let specs = self.persist.lock().expect("persist");
        item.iter()
            .filter(|(key, _)| !specs.iter().any(|spec| spec.destination(key)))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect()
    }

    async fn open_tx<T: crate::entity::Entity>(&self, read: &RowRead<T>, needed: bool) -> Result<Option<UnitOfWorkTransaction>> {
        if !read.connection.is_open() {
            read.connection.open().await?;
        }
        if !needed {
            return Ok(None);
        }
        let mut work = UnitOfWorkTransaction::new(Arc::clone(&read.connection));
        work.begin().await?;
        Ok(Some(work))
    }

    async fn close_tx(&self, tx: Option<UnitOfWorkTransaction>, ok: bool) -> Result<()> {
        let Some(mut work) = tx else {
            return Ok(());
        };
        if ok {
            if let Err(error) = work.commit().await {
                work.abort().await?;
                return Err(error);
            }
            Ok(())
        } else {
            work.abort().await
        }
    }
}

fn ensure_one_row(verb: &str, response: &Response) -> Result<()> {
    if response.rows_affected == 1 {
        Ok(())
    } else {
        Err(DatasourceError::message(format!(
            "{verb} affected {} rows",
            response.rows_affected
        )))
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
