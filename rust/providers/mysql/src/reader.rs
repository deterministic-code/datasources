use crate::command::{named_params, row_record_with_names};
use crate::connection::{map_err, MysqlConnection};
use crate::MysqlDriver;
use async_trait::async_trait;
use datasources::{statement_parameters, Reader, Result, Row, Value};
use futures_core::Stream;
use mysql_async::prelude::Queryable;
use mysql_async::Conn;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

struct State {
    sets: Vec<Vec<Row>>,
    set: usize,
    index: isize,
    current: Option<Row>,
}

pub(crate) struct MysqlReader {
    state: Mutex<State>,
}

impl MysqlReader {
    pub(crate) async fn open(
        connection: &MysqlConnection,
        statements: Vec<String>,
        params: HashMap<String, Value>,
    ) -> Result<Self> {
        let mut session = connection.session().await?;
        let sets = match result_sets(session.conn()?, &statements, &params).await {
            Ok(sets) => sets,
            Err(error) => {
                let mut session = connection.retry(session, error).await?;
                result_sets(session.conn()?, &statements, &params)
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
impl Reader for MysqlReader {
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
    conn: &mut Conn,
    statements: &[String],
    params: &HashMap<String, Value>,
) -> std::result::Result<Vec<Vec<Row>>, mysql_async::Error> {
    let mut sets = Vec::new();
    for sql in statements {
        let names = statement_parameters(sql);
        let used = params
            .iter()
            .filter(|(name, _)| {
                names
                    .iter()
                    .any(|found| found == name.trim_start_matches(['$', '@', ':']))
            })
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        sets.extend(iter_sets(conn, sql, &used).await?);
    }
    Ok(sets)
}

async fn iter_sets(
    conn: &mut Conn,
    sql: &str,
    params: &HashMap<String, Value>,
) -> std::result::Result<Vec<Vec<Row>>, mysql_async::Error> {
    let mut result = conn
        .exec_iter(MysqlDriver::placeholders(sql), named_params(params))
        .await?;
    let mut sets = Vec::new();
    while let Some(mut stream) = result.stream().await? {
        let columns = stream.columns_ref().len();
        let names = Arc::new(
            stream
                .columns_ref()
                .iter()
                .map(|column| column.name_str().into_owned())
                .collect::<Vec<_>>(),
        );
        let mut rows = Vec::new();
        while let Some(row) = pull(Pin::new(&mut stream)).await? {
            rows.push(row_record_with_names(row, Arc::clone(&names)));
        }
        if columns > 0 {
            sets.push(rows);
        }
    }
    Ok(sets)
}

async fn pull<S, T, E>(mut stream: Pin<&mut S>) -> std::result::Result<Option<T>, E>
where
    S: Stream<Item = std::result::Result<T, E>> + Unpin + ?Sized,
{
    std::future::poll_fn(|cx| stream.as_mut().poll_next(cx))
        .await
        .transpose()
}
