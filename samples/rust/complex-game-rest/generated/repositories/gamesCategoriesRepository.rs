use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::GamesCategory;
use super::super::schemas::games_categories_schema;
use std::sync::Arc;

pub struct GamesCategoriesRepository {
    pub(crate) inner: Arc<CRUDRepository<GamesCategory>>,
}

impl GamesCategoriesRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "GamesCategory".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("GamesCategory".into(), "games_categories".into()),
        ])));
        options.schema = games_categories_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "game_id".into(), "category_id".into()];
        options.create_properties = Some(vec!["game_id".into(), "category_id".into()]);
        options.update_properties = Some(vec!["uuid".into(), "game_id".into(), "category_id".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "GamesCategory".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("GamesCategory".into(), "games_categories".into()),
        ])));
        options.schema = games_categories_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "game_id".into(), "category_id".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "game_id".into(), "category_id".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "game_id".into(), "category_id".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<GamesCategory>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<GamesCategory>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "GamesCategory".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("GamesCategory".into(), "games_categories".into()),
        ])));
        options.schema = games_categories_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "game_id".into(), "category_id".into()];
        let repo = ReadonlyRepository::<GamesCategory>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for GamesCategoriesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud GamesCategoriesRepository, GamesCategory, "GamesCategory");
pub fn games_categories_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = GamesCategoriesRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
