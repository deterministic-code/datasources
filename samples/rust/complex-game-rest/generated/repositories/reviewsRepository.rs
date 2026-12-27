use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::Review;
use super::super::schemas::reviews_schema;
use std::sync::Arc;

pub struct ReviewsRepository {
    pub(crate) inner: Arc<CRUDRepository<Review>>,
}

impl ReviewsRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Review".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Review".into(), "reviews".into()),
        ])));
        options.schema = reviews_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "game_id".into(), "user_id".into(), "description".into(), "rating".into(), "is_approved".into()];
        options.create_properties = Some(vec!["game_id".into(), "user_id".into(), "description".into(), "rating".into(), "is_approved".into()]);
        options.update_properties = Some(vec!["uuid".into(), "game_id".into(), "user_id".into(), "description".into(), "rating".into(), "is_approved".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Review".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Review".into(), "reviews".into()),
        ])));
        options.schema = reviews_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "game_id".into(), "user_id".into(), "description".into(), "rating".into(), "is_approved".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "game_id".into(), "user_id".into(), "description".into(), "rating".into(), "is_approved".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "game_id".into(), "user_id".into(), "description".into(), "rating".into(), "is_approved".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<Review>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Review>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Review".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Review".into(), "reviews".into()),
        ])));
        options.schema = reviews_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "game_id".into(), "user_id".into(), "description".into(), "rating".into(), "is_approved".into()];
        let repo = ReadonlyRepository::<Review>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for ReviewsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud ReviewsRepository, Review, "Review");
pub fn reviews_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = ReviewsRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
