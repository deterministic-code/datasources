use crate::command::MysqlCommand;
use crate::isolation_sql::IsolationSql;
use crate::transaction::MysqlTransaction;
use async_trait::async_trait;
use datasources::{Command, Connection, DatasourceError, IsolationLevel, Result, Transaction};
use mysql_async::prelude::Queryable;
use mysql_async::Conn;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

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

pub struct MysqlConnection {
    pub url: String,
    pub(crate) opened: Arc<Mutex<bool>>,
    pub(crate) conn: Arc<tokio::sync::Mutex<Option<Conn>>>,
    pub(crate) in_transaction: Arc<Mutex<bool>>,
}

impl MysqlConnection {
    pub fn new(url: Option<String>) -> Self {
        Self {
            url: url.unwrap_or_default(),
            opened: Arc::new(Mutex::new(false)),
            conn: Arc::new(tokio::sync::Mutex::new(None)),
            in_transaction: Arc::new(Mutex::new(false)),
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
            conn: self.conn.clone(),
            in_transaction: self.in_transaction.clone(),
        }
    }

    pub(crate) async fn lock_conn(&self) -> Result<tokio::sync::MutexGuard<'_, Option<Conn>>> {
        self.ensure_open()?;
        let slot = self.conn.lock().await;
        if slot.is_none() {
            return Err(DatasourceError::message("Connection is not open"));
        }
        Ok(slot)
    }

    pub fn ensure_open(&self) -> Result<()> {
        if !*self.opened.lock().unwrap() {
            return Err(DatasourceError::message("Connection is not open"));
        }
        Ok(())
    }

    pub(crate) fn set_in_transaction(&self, value: bool) {
        *self.in_transaction.lock().unwrap() = value;
    }

    pub(crate) fn in_transaction(&self) -> bool {
        *self.in_transaction.lock().unwrap()
    }

    async fn connect(url: &str) -> Result<Conn> {
        let mut conn = Conn::from_url(url).await.map_err(map_err)?;
        conn.query_drop("SET SESSION sql_mode = CONCAT(@@sql_mode, ',ANSI_QUOTES')")
            .await
            .map_err(map_err)?;
        Ok(conn)
    }

    pub(crate) fn conn_mut(slot: &mut Option<Conn>) -> Result<&mut Conn> {
        slot.as_mut()
            .ok_or_else(|| DatasourceError::message("Connection is not open"))
    }

    pub(crate) async fn try_reconnect(
        &self,
        slot: &mut Option<Conn>,
        error: &mysql_async::Error,
    ) -> Result<bool> {
        if !is_closed_or_io(error) || self.in_transaction() {
            return Ok(false);
        }
        *slot = None;
        *slot = Some(Self::connect(&self.url).await?);
        Ok(true)
    }

    pub(crate) async fn exec(&self, sql: &str) -> Result<()> {
        let mut slot = self.lock_conn().await?;
        match Self::conn_mut(&mut slot)?.query_drop(sql).await {
            Ok(()) => Ok(()),
            Err(error) => {
                if !self.try_reconnect(&mut slot, &error).await? {
                    return Err(map_err(error));
                }
                Self::conn_mut(&mut slot)?
                    .query_drop(sql)
                    .await
                    .map_err(map_err)
            }
        }
    }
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
        Arc::new(MysqlCommand::new(Arc::new(self.share())))
    }

    async fn open(&self) -> Result<()> {
        if *self.opened.lock().unwrap() {
            return Err(DatasourceError::message("Connection is already open"));
        }
        let mut slot = self.conn.lock().await;
        if slot.is_some() {
            *self.opened.lock().unwrap() = true;
            return Ok(());
        }
        *slot = Some(Self::connect(&self.url).await?);
        drop(slot);
        *self.opened.lock().unwrap() = true;
        Ok(())
    }

    async fn close(&self) -> Result<()> {
        *self.opened.lock().unwrap() = false;
        self.set_in_transaction(false);
        *self.conn.lock().await = None;
        Ok(())
    }

    async fn start_transaction(
        &self,
        isolation: Option<IsolationLevel>,
    ) -> Result<Arc<dyn Transaction>> {
        self.ensure_open()?;
        let isolation = isolation.unwrap_or(IsolationLevel::ReadCommitted);
        self.exec(&format!(
            "SET TRANSACTION ISOLATION LEVEL {}",
            IsolationSql::of(isolation)
        ))
        .await?;
        self.exec("START TRANSACTION").await?;
        self.set_in_transaction(true);
        Ok(Arc::new(MysqlTransaction::new(self.share(), isolation)))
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
