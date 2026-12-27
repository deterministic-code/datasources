use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::ContactChangeLog;
use super::super::schemas::contact_change_log_schema;
use std::sync::Arc;

pub struct ContactChangeLogsRepository {
    pub(crate) inner: Arc<CRUDRepository<ContactChangeLog>>,
}

impl ContactChangeLogsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "ContactChangeLog".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("ContactChangeLog".into(), "contact_change_logs".into()),
    ])));
    options.schema = contact_change_log_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "occurred_at".into(), "contact_id".into(), "changed_by".into(), "change_summary".into()];
    options.create_properties = Some(vec!["occurred_at".into(), "contact_id".into(), "changed_by".into(), "change_summary".into()]);
    options.update_properties = Some(vec!["occurred_at".into(), "contact_id".into(), "changed_by".into(), "change_summary".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<ContactChangeLog>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<ContactChangeLog>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "ContactChangeLog".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactChangeLog".into(), "contact_change_logs".into()),
        ])));
        options.schema = contact_change_log_schema();
        options.read_properties = vec!["id".into(), "occurred_at".into(), "contact_id".into(), "changed_by".into(), "change_summary".into()];
        let repo = ReadonlyRepository::<ContactChangeLog>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for ContactChangeLogsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud ContactChangeLogsRepository, ContactChangeLog, "ContactChangeLog");
pub fn contact_change_logs_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = ContactChangeLogsRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
