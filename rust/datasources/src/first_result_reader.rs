use crate::reader::Reader;
use crate::result::Result;
use crate::row::Row;
use async_trait::async_trait;
use std::sync::Mutex;

struct State {
    sets: Vec<Vec<Row>>,
    set: usize,
    index: isize,
    current: Option<Row>,
}

pub struct FirstResultReader {
    state: Mutex<State>,
}

impl FirstResultReader {
    pub async fn capture(live: Box<dyn Reader>) -> Result<(Box<dyn Reader>, Vec<Row>)> {
        let captured = async {
            let mut sets = Vec::new();
            loop {
                let mut rows = Vec::new();
                while live.next().await? {
                    if let Some(row) = live.take_current() {
                        rows.push(row);
                    }
                }
                sets.push(rows);
                if !live.next_result().await? {
                    break;
                }
            }
            Ok(sets)
        }
        .await;
        live.close().await?;
        let sets = captured?;
        let first = sets.first().cloned().unwrap_or_default();
        Ok((
            Box::new(Self {
                state: Mutex::new(State {
                    sets,
                    set: 0,
                    index: -1,
                    current: None,
                }),
            }) as Box<dyn Reader>,
            first,
        ))
    }
}

#[async_trait]
impl Reader for FirstResultReader {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};
    use std::thread::JoinHandle;

    struct Held {
        stop: Mutex<Option<mpsc::Sender<()>>>,
        finished: Arc<Mutex<bool>>,
        task: Mutex<Option<JoinHandle<()>>>,
    }

    impl Held {
        fn start() -> Self {
            let (tx, rx) = mpsc::channel();
            let finished = Arc::new(Mutex::new(false));
            let done = finished.clone();
            Self {
                stop: Mutex::new(Some(tx)),
                finished,
                task: Mutex::new(Some(std::thread::spawn(move || {
                    let _ = rx.recv();
                    *done.lock().expect("reader") = true;
                }))),
            }
        }
    }

    #[async_trait]
    impl Reader for Held {
        fn current(&self) -> Option<Row> {
            None
        }

        async fn next(&self) -> Result<bool> {
            Ok(false)
        }

        async fn close(&self) -> Result<()> {
            if let Some(stop) = self.stop.lock().expect("reader").take() {
                let _ = stop.send(());
            }
            if let Some(task) = self.task.lock().expect("reader").take() {
                let _ = task.join();
            }
            Ok(())
        }
    }

    #[tokio::test]
    async fn capture_awaits_close_before_return() {
        let live = Held::start();
        let finished = live.finished.clone();
        FirstResultReader::capture(Box::new(live)).await.unwrap();
        assert!(*finished.lock().expect("reader"));
    }
}
