use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::GameSetting;
use super::super::schemas::game_settings_schema;
use std::sync::Arc;

pub struct GameSettingsRepository {
    pub(crate) inner: Arc<CRUDRepository<GameSetting>>,
}

impl GameSettingsRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "GameSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("GameSetting".into(), "game_settings".into()),
        ])));
        options.schema = game_settings_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "game_id".into(), "name".into(), "value".into()];
        options.create_properties = Some(vec!["game_id".into(), "name".into(), "value".into()]);
        options.update_properties = Some(vec!["uuid".into(), "game_id".into(), "name".into(), "value".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "GameSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("GameSetting".into(), "game_settings".into()),
        ])));
        options.schema = game_settings_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "game_id".into(), "name".into(), "value".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "game_id".into(), "name".into(), "value".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "game_id".into(), "name".into(), "value".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<GameSetting>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<GameSetting>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "GameSetting".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("GameSetting".into(), "game_settings".into()),
        ])));
        options.schema = game_settings_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "game_id".into(), "name".into(), "value".into()];
        let repo = ReadonlyRepository::<GameSetting>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for GameSettingsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud GameSettingsRepository, GameSetting, "GameSetting");
pub fn game_settings_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = GameSettingsRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
