use crate::command::{as_params, bind_pairs, from_sql};
use crate::connection::{map_err, SqliteConnection};
use crate::converters;
use async_trait::async_trait;
use datasources::{
    split_statements, DatasourceError, Reader, Result, Row, Schema, TypeConverter, Value,
};
use rusqlite::Connection as SqliteDb;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type CellConverter = Box<dyn TypeConverter<Value, Value> + Send + Sync>;

struct State {
    sets: Vec<Vec<Row>>,
    set: usize,
    index: isize,
    current: Option<Row>,
}

pub(crate) struct SqliteReader {
    state: Mutex<State>,
}

impl SqliteReader {
    pub(crate) fn open(
        connection: &SqliteConnection,
        sql: &str,
        params: &HashMap<String, Value>,
        pooled: bool,
        schema: Option<&Schema>,
    ) -> Result<Self> {
        let statements = split_statements(sql);
        let sets = if pooled {
            collect_pooled(connection, &statements, params, schema)?
        } else {
            collect_primary(connection, &statements, params, schema)?
        };
        Ok(Self {
            state: Mutex::new(State {
                sets,
                set: 0,
                index: -1,
                current: None,
            }),
        })
    }
}

#[async_trait]
impl Reader for SqliteReader {
    fn current(&self) -> Option<Row> {
        self.state.lock().expect("reader").current.clone()
    }

    fn take_current(&self) -> Option<Row> {
        self.state.lock().expect("reader").current.take()
    }

    async fn next(&self) -> Result<bool> {
        let mut state = self.state.lock().expect("reader");
        if state.set >= state.sets.len() {
            state.current = None;
            return Ok(false);
        }
        state.index += 1;
        let i = state.index as usize;
        let set = state.set;
        if i < state.sets[set].len() {
            state.current = Some(std::mem::take(&mut state.sets[set][i]));
            Ok(true)
        } else {
            state.current = None;
            Ok(false)
        }
    }

    async fn next_result(&self) -> Result<bool> {
        let mut state = self.state.lock().expect("reader");
        state.current = None;
        state.index = -1;
        state.set += 1;
        Ok(state.set < state.sets.len())
    }
}

fn collect_pooled(
    connection: &SqliteConnection,
    statements: &[String],
    params: &HashMap<String, Value>,
    schema: Option<&Schema>,
) -> Result<Vec<Vec<Row>>> {
    if connection.pinned {
        return collect_primary(connection, statements, params, schema);
    }
    match connection.pool() {
        Some(pool) => match pool.checkout()? {
            Some(checkout) => collect_sets(checkout.db(), statements, params, schema),
            None => collect_primary(connection, statements, params, schema),
        },
        None => collect_primary(connection, statements, params, schema),
    }
}

fn collect_primary(
    connection: &SqliteConnection,
    statements: &[String],
    params: &HashMap<String, Value>,
    schema: Option<&Schema>,
) -> Result<Vec<Vec<Row>>> {
    let db = connection.db.lock().unwrap();
    let conn = db
        .as_ref()
        .ok_or_else(|| DatasourceError::message("Connection is not open"))?;
    collect_sets(conn, statements, params, schema)
}

fn collect_sets(
    conn: &SqliteDb,
    statements: &[String],
    params: &HashMap<String, Value>,
    schema: Option<&Schema>,
) -> Result<Vec<Vec<Row>>> {
    if statements.is_empty() {
        return Ok(Vec::new());
    }
    let pairs = bind_pairs(params);
    let mut sets = Vec::new();
    for sql in statements {
        let bound = as_params(&pairs);
        let mut stmt = conn.prepare(sql).map_err(map_err)?;
        let names = Arc::new(stmt.column_names().into_iter().map(str::to_string).collect::<Vec<_>>());
        let converters = column_converters(&names, schema);
        let mut rows = stmt.query(bound.as_slice()).map_err(map_err)?;
        let mut set = Vec::new();
        while let Some(row) = rows.next().map_err(map_err)? {
            set.push(map_row(&row, &names, &converters)?);
        }
        sets.push(set);
    }
    Ok(sets)
}

fn column_converters(names: &[String], schema: Option<&Schema>) -> Vec<Option<CellConverter>> {
    names
        .iter()
        .map(|name| {
            schema
                .and_then(|schema| schema.columns.get(name))
                .and_then(|column| converters::field(&column.type_name))
        })
        .collect()
}

fn map_row(row: &rusqlite::Row<'_>, names: &Arc<Vec<String>>, converters: &[Option<CellConverter>]) -> Result<Row> {
    let mut cells = Vec::with_capacity(names.len());
    for index in 0..names.len() {
        let cell = from_sql(row.get_ref(index).map_err(map_err)?);
        let cell = match converters.get(index).and_then(|converter| converter.as_ref()) {
            Some(converter) => converter.convert(&cell)?,
            None => cell,
        };
        cells.push(cell);
    }
    Ok(Row::from_shared_names(Arc::clone(names), cells))
}
