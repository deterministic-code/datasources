use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::ContactSetting;
use super::super::schemas::contact_settings_schema;
use std::sync::Arc;

pub struct ContactSettingsRepository {
    pub(crate) inner: Arc<CRUDRepository<ContactSetting>>,
}

impl ContactSettingsRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSetting".into(), "contact_settings".into()),
        ])));
        options.schema = contact_settings_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSetting".into(), "contact_settings".into()),
        ])));
        options.schema = contact_settings_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()];
        options.create_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()]);
        options.update_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()]);
        options
    })
    .add_for("mysql", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSetting".into(), "contact_settings".into()),
        ])));
        options.schema = contact_settings_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()];
        options.create_properties = Some(vec!["contact_id".into(), "key".into(), "value".into()]);
        options.update_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()]);
        options
    })
    .add_for("postgres", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSetting".into(), "contact_settings".into()),
        ])));
        options.schema = contact_settings_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()];
        options.create_properties = Some(vec!["contact_id".into(), "key".into(), "value".into()]);
        options.update_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<ContactSetting>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<ContactSetting>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "ContactSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactSetting".into(), "contact_settings".into()),
        ])));
        options.schema = contact_settings_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()];
        let repo = ReadonlyRepository::<ContactSetting>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for ContactSettingsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud ContactSettingsRepository, ContactSetting, "ContactSetting");
pub fn contact_settings_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = ContactSettingsRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
