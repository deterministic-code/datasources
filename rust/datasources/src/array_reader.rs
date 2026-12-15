use crate::reader::Reader;
use crate::result::Result;
use crate::row::Row;
use async_trait::async_trait;
use std::sync::Mutex;

struct State<T> {
    rows: Vec<Option<T>>,
    index: isize,
    current: Option<T>,
}

pub struct ArrayReader<T = Row> {
    state: Mutex<State<T>>,
}

impl<T> ArrayReader<T> {
    pub fn new(rows: Vec<T>) -> Self {
        Self {
            state: Mutex::new(State {
                rows: rows.into_iter().map(Some).collect(),
                index: -1,
                current: None,
            }),
        }
    }
}

#[async_trait]
impl<T> Reader<T> for ArrayReader<T>
where
    T: Clone + Send + Sync,
{
    fn current(&self) -> Option<T> {
        self.state.lock().expect("reader").current.clone()
    }

    fn take_current(&self) -> Option<T> {
        self.state.lock().expect("reader").current.take()
    }

    async fn next(&self) -> Result<bool> {
        let mut state = self.state.lock().expect("reader");
        state.index += 1;
        let i = state.index as usize;
        if i < state.rows.len() {
            state.current = state.rows[i].take();
            Ok(true)
        } else {
            state.current = None;
            Ok(false)
        }
    }
}
