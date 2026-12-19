use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::WardSetting;
use super::super::schemas::ward_setting_schema;
use std::sync::Arc;

pub struct WardSettingsRepository {
    pub(crate) inner: Arc<CRUDRepository<WardSetting>>,
}

impl WardSettingsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "WardSetting".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("WardSetting".into(), "ward_settings".into()),
    ])));
    options.schema = ward_setting_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "parent_region_id".into(), "parent_ward_id".into(), "name".into(), "value".into()];
    options.create_properties = Some(vec!["parent_region_id".into(), "parent_ward_id".into(), "name".into(), "value".into()]);
    options.update_properties = Some(vec!["parent_region_id".into(), "parent_ward_id".into(), "name".into(), "value".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<WardSetting>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<WardSetting>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "WardSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("WardSetting".into(), "ward_settings".into()),
        ])));
        options.schema = ward_setting_schema();
        options.read_properties = vec!["id".into(), "parent_region_id".into(), "parent_ward_id".into(), "name".into(), "value".into()];
        let repo = ReadonlyRepository::<WardSetting>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for WardSettingsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud WardSettingsRepository, WardSetting, "WardSetting");
pub fn ward_settings_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = WardSettingsRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
