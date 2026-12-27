use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::GameState;
use super::super::schemas::game_states_schema;
use std::sync::Arc;

pub struct GameStatesRepository {
    pub(crate) inner: Arc<CRUDRepository<GameState>>,
}

impl GameStatesRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "GameState".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("GameState".into(), "game_states".into()),
        ])));
        options.schema = game_states_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "game_id".into(), "user_id".into(), "state".into()];
        options.create_properties = Some(vec!["game_id".into(), "user_id".into(), "state".into()]);
        options.update_properties = Some(vec!["uuid".into(), "game_id".into(), "user_id".into(), "state".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "GameState".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("GameState".into(), "game_states".into()),
        ])));
        options.schema = game_states_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "game_id".into(), "user_id".into(), "state".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "game_id".into(), "user_id".into(), "state".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "game_id".into(), "user_id".into(), "state".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<GameState>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<GameState>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "GameState".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("GameState".into(), "game_states".into()),
        ])));
        options.schema = game_states_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "game_id".into(), "user_id".into(), "state".into()];
        let repo = ReadonlyRepository::<GameState>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for GameStatesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud GameStatesRepository, GameState, "GameState");
pub fn game_states_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = GameStatesRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
