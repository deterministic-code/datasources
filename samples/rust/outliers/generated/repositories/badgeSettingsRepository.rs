use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::BadgeSetting;
use super::super::schemas::badge_setting_schema;
use std::sync::Arc;

pub struct BadgeSettingsRepository {
    pub(crate) inner: Arc<CRUDRepository<BadgeSetting>>,
}

impl BadgeSettingsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "BadgeSetting".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("BadgeSetting".into(), "badge_settings".into()),
    ])));
    options.schema = badge_setting_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "parent_badge_id".into(), "parent_code".into(), "name".into(), "value".into()];
    options.create_properties = Some(vec!["parent_badge_id".into(), "parent_code".into(), "name".into(), "value".into()]);
    options.update_properties = Some(vec!["parent_badge_id".into(), "parent_code".into(), "name".into(), "value".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<BadgeSetting>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<BadgeSetting>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "BadgeSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("BadgeSetting".into(), "badge_settings".into()),
        ])));
        options.schema = badge_setting_schema();
        options.read_properties = vec!["id".into(), "parent_badge_id".into(), "parent_code".into(), "name".into(), "value".into()];
        let repo = ReadonlyRepository::<BadgeSetting>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for BadgeSettingsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud BadgeSettingsRepository, BadgeSetting, "BadgeSetting");
pub fn badge_settings_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = BadgeSettingsRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
