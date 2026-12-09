use crate::command::PostgresCommand;
use crate::transaction::PostgresTransaction;
use async_trait::async_trait;
use datasources::{
    Command, Connection, DatasourceError, DatasourceUrlParser, IsolationLevel, Result, Transaction,
};
use deadpool_postgres::{Manager, ManagerConfig, Object, Pool, RecyclingMethod};
use std::collections::HashMap;
use std::ops::Deref;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use tokio_postgres::types::Type;
use tokio_postgres::{Client, Config, NoTls};

pub(crate) fn isolation_sql(isolation: IsolationLevel) -> &'static str {
    match isolation {
        IsolationLevel::ReadUncommitted => "READ UNCOMMITTED",
        IsolationLevel::ReadCommitted => "READ COMMITTED",
        IsolationLevel::RepeatableRead => "REPEATABLE READ",
        IsolationLevel::Serializable => "SERIALIZABLE",
    }
}

pub(crate) fn map_err(error: tokio_postgres::Error) -> DatasourceError {
    let mut text = error.to_string();
    let mut current = std::error::Error::source(&error);
    while let Some(next) = current {
        text.push_str(": ");
        text.push_str(&next.to_string());
        current = next.source();
    }
    DatasourceError::message(text)
}

pub(crate) fn is_closed_or_io(error: &tokio_postgres::Error) -> bool {
    if error.is_closed() {
        return true;
    }
    let mut current = std::error::Error::source(error);
    while let Some(next) = current {
        if next.downcast_ref::<std::io::Error>().is_some() {
            return true;
        }
        current = next.source();
    }
    false
}

pub(crate) struct Session {
    kind: SessionKind,
}

enum SessionKind {
    Pooled(Object),
    Pinned(tokio::sync::OwnedMutexGuard<Option<Object>>),
}

impl Session {
    pub(crate) fn client(&self) -> Result<&Client> {
        let object = match &self.kind {
            SessionKind::Pooled(object) => object,
            SessionKind::Pinned(slot) => match slot.deref() {
                Some(object) => object,
                None => return Err(DatasourceError::message("Connection is not open")),
            },
        };
        Ok(object.deref().deref())
    }

    fn can_retry(&self, error: &tokio_postgres::Error) -> bool {
        matches!(self.kind, SessionKind::Pooled(_)) && is_closed_or_io(error)
    }
}

pub struct PostgresConnection {
    pub url: String,
    pub schema: Option<String>,
    pub(crate) opened: Arc<Mutex<bool>>,
    pub(crate) pool: Arc<Mutex<Option<Pool>>>,
    pub(crate) pinned: Arc<tokio::sync::Mutex<Option<Object>>>,
    pub(crate) pin: bool,
}

impl PostgresConnection {
    pub fn new(url: Option<String>, schema: Option<String>) -> Self {
        Self {
            url: url.unwrap_or_default(),
            schema,
            opened: Arc::new(Mutex::new(false)),
            pool: Arc::new(Mutex::new(None)),
            pinned: Arc::new(tokio::sync::Mutex::new(None)),
            pin: false,
        }
    }

    pub fn from_options(options: Option<&HashMap<String, String>>) -> Arc<dyn Connection> {
        let url = options.and_then(|o| o.get("DATASOURCE_URL").cloned());
        let schema = url
            .as_deref()
            .and_then(DatasourceUrlParser::parse)
            .and_then(|parsed| parsed.schema);
        Arc::new(PostgresConnection::new(url, schema))
    }

    pub(crate) fn share(&self) -> Self {
        Self {
            url: self.url.clone(),
            schema: self.schema.clone(),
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

    async fn checkout(&self) -> Result<Object> {
        let object = self
            .pool()?
            .get()
            .await
            .map_err(|error| DatasourceError::message(error.to_string()))?;
        if let Some(schema) = &self.schema {
            object
                .batch_execute(&format!("SET search_path TO {schema}"))
                .await
                .map_err(map_err)?;
        }
        Ok(object)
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
            kind: SessionKind::Pooled(self.checkout().await?),
        })
    }

    pub(crate) async fn retry(
        &self,
        session: Session,
        error: tokio_postgres::Error,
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
        let session = self.session().await?;
        match session.client()?.batch_execute(sql).await {
            Ok(()) => Ok(()),
            Err(error) => {
                let session = self.retry(session, error).await?;
                session.client()?.batch_execute(sql).await.map_err(map_err)
            }
        }
    }

    pub(crate) async fn finish(&self, sql: &str) -> Result<()> {
        let result = self.exec(sql).await;
        self.release_pin().await;
        result
    }
}

fn pool_size(url: &str) -> usize {
    DatasourceUrlParser::parse(url)
        .and_then(|parsed| {
            parsed
                .options
                .get("pool_max")
                .or_else(|| parsed.options.get("max_size"))
                .cloned()
        })
        .and_then(|value| value.parse().ok())
        .filter(|size: &usize| *size > 0)
        .unwrap_or(16)
}

fn build_pool(url: &str) -> Result<Pool> {
    let config = Config::from_str(&connect_url(url))
        .map_err(|error| DatasourceError::message(error.to_string()))?;
    let manager = Manager::from_config(
        config,
        NoTls,
        ManagerConfig {
            recycling_method: RecyclingMethod::Fast,
        },
    );
    Pool::builder(manager)
        .max_size(pool_size(url))
        .build()
        .map_err(|error| DatasourceError::message(error.to_string()))
}

#[async_trait]
impl Connection for PostgresConnection {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn provider(&self) -> &str {
        "postgres"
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
        Arc::new(PostgresCommand::new(Arc::new(connection)))
    }

    async fn open(&self) -> Result<()> {
        if *self.opened.lock().unwrap() {
            return Err(DatasourceError::message("Connection is already open"));
        }
        if self.pool.lock().unwrap().is_some() {
            *self.opened.lock().unwrap() = true;
            return Ok(());
        }
        let pool = build_pool(&self.url)?;
        drop(
            pool.get()
                .await
                .map_err(|error| DatasourceError::message(error.to_string()))?,
        );
        *self.pool.lock().unwrap() = Some(pool);
        *self.opened.lock().unwrap() = true;
        Ok(())
    }

    async fn close(&self) -> Result<()> {
        *self.opened.lock().unwrap() = false;
        self.release_pin().await;
        if let Some(pool) = self.pool.lock().unwrap().take() {
            pool.close();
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
        let object = self.checkout().await?;
        object
            .batch_execute(&format!(
                "BEGIN ISOLATION LEVEL {}",
                isolation_sql(isolation)
            ))
            .await
            .map_err(map_err)?;
        *slot = Some(object);
        Ok(Arc::new(PostgresTransaction::new(
            self.share_pinned(),
            isolation,
        )))
    }
}

pub(crate) async fn prepared(
    client: &Client,
    sql: &str,
    types: &[Type],
) -> std::result::Result<tokio_postgres::Statement, tokio_postgres::Error> {
    client.prepare_typed(sql, types).await
}

pub(crate) fn connect_url(url: &str) -> String {
    let Some(parsed) = DatasourceUrlParser::parse(url) else {
        return url.to_string();
    };
    if parsed.schema.is_none() {
        return url.to_string();
    }
    let mut out = format!("{}://", parsed.provider);
    match (&parsed.username, &parsed.password) {
        (Some(user), Some(password)) => out.push_str(&format!("{user}:{password}@")),
        (Some(user), None) => out.push_str(&format!("{user}@")),
        _ => {}
    }
    if let Some(host) = &parsed.host {
        out.push_str(host);
    }
    if let Some(port) = parsed.port {
        out.push_str(&format!(":{port}"));
    }
    out.push_str(&parsed.path);
    let query: Vec<_> = parsed
        .options
        .iter()
        .filter(|(key, _)| *key != "pool_max" && *key != "max_size")
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    if !query.is_empty() {
        out.push('?');
        out.push_str(&query.join("&"));
    }
    out
}
