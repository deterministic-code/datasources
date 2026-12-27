use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::UserSetting;
use super::super::schemas::user_settings_schema;
use std::sync::Arc;

pub struct UserSettingsRepository {
    pub(crate) inner: Arc<CRUDRepository<UserSetting>>,
}

impl UserSettingsRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "UserSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("UserSetting".into(), "user_settings".into()),
        ])));
        options.schema = user_settings_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "user_id".into(), "name".into(), "value".into()];
        options.create_properties = Some(vec!["user_id".into(), "name".into(), "value".into()]);
        options.update_properties = Some(vec!["uuid".into(), "user_id".into(), "name".into(), "value".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "UserSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("UserSetting".into(), "user_settings".into()),
        ])));
        options.schema = user_settings_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "user_id".into(), "name".into(), "value".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "user_id".into(), "name".into(), "value".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "user_id".into(), "name".into(), "value".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<UserSetting>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<UserSetting>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "UserSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("UserSetting".into(), "user_settings".into()),
        ])));
        options.schema = user_settings_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "user_id".into(), "name".into(), "value".into()];
        let repo = ReadonlyRepository::<UserSetting>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for UserSettingsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud UserSettingsRepository, UserSetting, "UserSetting");
pub fn user_settings_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = UserSettingsRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
