use crate::bind::{param_types, to_postgres};
use crate::command::{box_value, row_record_with_names};
use crate::connection::{map_err, prepared, PostgresConnection};
use async_trait::async_trait;
use datasources::{Reader, Result, Row, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio_postgres::types::ToSql;
use tokio_postgres::Client;

struct State {
    sets: Vec<Vec<Row>>,
    set: usize,
    index: isize,
    current: Option<Row>,
}

pub(crate) struct PostgresReader {
    state: Mutex<State>,
}

impl PostgresReader {
    pub(crate) async fn open(
        connection: &PostgresConnection,
        statements: Vec<String>,
        params: HashMap<String, Value>,
    ) -> Result<Self> {
        let session = connection.session().await?;
        let sets = match result_sets(session.client()?, &statements, &params).await {
            Ok(sets) => sets,
            Err(error) => {
                let session = connection.retry(session, error).await?;
                result_sets(session.client()?, &statements, &params)
                    .await
                    .map_err(map_err)?
            }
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
impl Reader for PostgresReader {
    fn current(&self) -> Option<Row> {
        self.state.lock().expect("reader").current.clone()
    }

    fn take_current(&self) -> Option<Row> {
        self.state.lock().expect("reader").current.take()
    }

    async fn close(&self) -> Result<()> {
        Ok(())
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

async fn result_sets(
    client: &Client,
    statements: &[String],
    params: &HashMap<String, Value>,
) -> std::result::Result<Vec<Vec<Row>>, tokio_postgres::Error> {
    let mut sets = Vec::new();
    for sql in statements {
        let (text, values) = to_postgres(sql, params);
        let boxed: Vec<Box<dyn ToSql + Sync + Send>> = values.iter().map(box_value).collect();
        let refs: Vec<&(dyn ToSql + Sync)> =
            boxed.iter().map(|value| value.as_ref() as _).collect();
        let statement = prepared(client, &text, &param_types(&values)).await?;
        let names = Arc::new(
            statement
                .columns()
                .iter()
                .map(|column| column.name().to_string())
                .collect::<Vec<_>>(),
        );
        let rows = client.query(&statement, &refs).await?;
        sets.push(
            rows.iter()
                .map(|row| row_record_with_names(row, Arc::clone(&names)))
                .collect(),
        );
    }
    Ok(sets)
}
