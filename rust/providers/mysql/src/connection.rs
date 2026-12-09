use crate::command::MysqlCommand;
use crate::isolation_sql::IsolationSql;
use crate::transaction::MysqlTransaction;
use async_trait::async_trait;
use datasources::{Command, Connection, DatasourceError, IsolationLevel, Result, Transaction};
use mysql_async::prelude::Queryable;
use mysql_async::{Conn, Opts, OptsBuilder, Pool};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const ANSI_QUOTES: &str = "SET SESSION sql_mode = CONCAT(@@sql_mode, ',ANSI_QUOTES')";

pub(crate) fn map_err(error: mysql_async::Error) -> DatasourceError {
    DatasourceError::message(error.to_string())
}

pub(crate) fn is_closed_or_io(error: &mysql_async::Error) -> bool {
    match error {
        mysql_async::Error::Io(_) => true,
        mysql_async::Error::Driver(mysql_async::DriverError::ConnectionClosed) => true,
        mysql_async::Error::Server(server) if matches!(server.code, 1927 | 2006 | 2013 | 4031) => {
            true
        }
        _ => false,
    }
}

pub(crate) struct Session {
    kind: SessionKind,
}

enum SessionKind {
    Pooled(Conn),
    Pinned(tokio::sync::OwnedMutexGuard<Option<Conn>>),
}

impl Session {
    pub(crate) fn conn(&mut self) -> Result<&mut Conn> {
        match &mut self.kind {
            SessionKind::Pooled(conn) => Ok(conn),
            SessionKind::Pinned(slot) => slot
                .as_mut()
                .ok_or_else(|| DatasourceError::message("Connection is not open")),
        }
    }

    fn can_retry(&self, error: &mysql_async::Error) -> bool {
        matches!(self.kind, SessionKind::Pooled(_)) && is_closed_or_io(error)
    }
}

pub struct MysqlConnection {
    pub url: String,
    pub(crate) opened: Arc<Mutex<bool>>,
    pub(crate) pool: Arc<Mutex<Option<Pool>>>,
    pub(crate) pinned: Arc<tokio::sync::Mutex<Option<Conn>>>,
    pub(crate) pin: bool,
}

impl MysqlConnection {
    pub fn new(url: Option<String>) -> Self {
        Self {
            url: url.unwrap_or_default(),
            opened: Arc::new(Mutex::new(false)),
            pool: Arc::new(Mutex::new(None)),
            pinned: Arc::new(tokio::sync::Mutex::new(None)),
            pin: false,
        }
    }

    pub fn from_options(options: Option<&HashMap<String, String>>) -> Arc<dyn Connection> {
        let url = options.and_then(|o| o.get("DATASOURCE_URL").cloned());
        Arc::new(MysqlConnection::new(url))
    }

    pub(crate) fn share(&self) -> Self {
        Self {
            url: self.url.clone(),
            opened: self.opened.clone(),
            pool: self.pool.clone(),
            pinned: self.pinned.clone(),
            pin: false,
        }
    }

    pub(crate) fn share_pinned(&self) -> Self {
        Self {
            pin: true,
            ..self.share()
        }
    }

    pub fn ensure_open(&self) -> Result<()> {
        if !*self.opened.lock().unwrap() {
            return Err(DatasourceError::message("Connection is not open"));
        }
        Ok(())
    }

    fn pool(&self) -> Result<Pool> {
        self.pool
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| DatasourceError::message("Connection is not open"))
    }

    pub(crate) async fn session(&self) -> Result<Session> {
        self.ensure_open()?;
        let slot = self.pinned.clone().lock_owned().await;
        if slot.is_some() {
            return Ok(Session {
                kind: SessionKind::Pinned(slot),
            });
        }
        drop(slot);
        Ok(Session {
            kind: SessionKind::Pooled(self.pool()?.get_conn().await.map_err(map_err)?),
        })
    }

    pub(crate) async fn retry(
        &self,
        session: Session,
        error: mysql_async::Error,
    ) -> Result<Session> {
        if !session.can_retry(&error) {
            return Err(map_err(error));
        }
        drop(session);
        self.session().await
    }

    async fn release_pin(&self) {
        *self.pinned.lock().await = None;
    }

    pub(crate) async fn exec(&self, sql: &str) -> Result<()> {
        let mut session = self.session().await?;
        match session.conn()?.query_drop(sql).await {
            Ok(()) => Ok(()),
            Err(error) => {
                let mut session = self.retry(session, error).await?;
                session.conn()?.query_drop(sql).await.map_err(map_err)
            }
        }
    }
}

fn pool_opts(url: &str) -> Result<OptsBuilder> {
    let opts = Opts::from_url(url).map_err(|error| DatasourceError::message(error.to_string()))?;
    Ok(OptsBuilder::from_opts(opts).setup(vec![ANSI_QUOTES]))
}

#[async_trait]
impl Connection for MysqlConnection {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn provider(&self) -> &str {
        "mysql"
    }

    fn is_open(&self) -> bool {
        *self.opened.lock().unwrap()
    }

    fn create_command(&self) -> Arc<dyn Command> {
        let connection = if self.pin {
            self.share_pinned()
        } else {
            self.share()
        };
        Arc::new(MysqlCommand::new(Arc::new(connection)))
    }

    async fn open(&self) -> Result<()> {
        if *self.opened.lock().unwrap() {
            return Err(DatasourceError::message("Connection is already open"));
        }
        if self.pool.lock().unwrap().is_some() {
            *self.opened.lock().unwrap() = true;
            return Ok(());
        }
        let pool = Pool::new(pool_opts(&self.url)?);
        drop(pool.get_conn().await.map_err(map_err)?);
        *self.pool.lock().unwrap() = Some(pool);
        *self.opened.lock().unwrap() = true;
        Ok(())
    }

    async fn close(&self) -> Result<()> {
        *self.opened.lock().unwrap() = false;
        self.release_pin().await;
        let pool = self.pool.lock().unwrap().take();
        if let Some(pool) = pool {
            pool.disconnect().await.map_err(map_err)?;
        }
        Ok(())
    }

    async fn start_transaction(
        &self,
        isolation: Option<IsolationLevel>,
    ) -> Result<Arc<dyn Transaction>> {
        self.ensure_open()?;
        let mut slot = self.pinned.lock().await;
        if slot.is_some() {
            return Err(DatasourceError::message("Transaction is already open"));
        }
        let isolation = isolation.unwrap_or(IsolationLevel::ReadCommitted);
        let mut conn = self.pool()?.get_conn().await.map_err(map_err)?;
        conn.query_drop(format!(
            "SET TRANSACTION ISOLATION LEVEL {}",
            IsolationSql::of(isolation)
        ))
        .await
        .map_err(map_err)?;
        conn.query_drop("START TRANSACTION")
            .await
            .map_err(map_err)?;
        *slot = Some(conn);
        Ok(Arc::new(MysqlTransaction::new(
            self.share_pinned(),
            isolation,
        )))
    }
}

impl MysqlConnection {
    pub(crate) async fn finish(&self, sql: &str) -> Result<()> {
        let result = self.exec(sql).await;
        self.release_pin().await;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_is_reconnectable() {
        let error = mysql_async::Error::Io(mysql_async::IoError::Io(std::io::Error::new(
            std::io::ErrorKind::ConnectionReset,
            "reset",
        )));
        assert!(is_closed_or_io(&error));
    }

    #[test]
    fn connection_closed_is_reconnectable() {
        let error = mysql_async::Error::Driver(mysql_async::DriverError::ConnectionClosed);
        assert!(is_closed_or_io(&error));
    }

    #[test]
    fn server_syntax_is_not_reconnectable() {
        let error = mysql_async::Error::Server(mysql_async::ServerError {
            code: 1064,
            message: "syntax".into(),
            state: "42000".into(),
        });
        assert!(!is_closed_or_io(&error));
    }
}
