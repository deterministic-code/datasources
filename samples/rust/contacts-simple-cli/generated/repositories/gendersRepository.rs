use datasources::{Connection, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::Gender;
use super::super::schemas::gender_schema;
use std::sync::Arc;

pub struct GendersRepository {
    pub(crate) inner: Arc<ReadonlyRepository<Gender>>,
}

impl GendersRepository {
    pub fn options() -> Result<ReadonlyRepositoryMappingOptions> {
    let mut options = ReadonlyRepositoryMappingOptions::default();
    options.entity = "Gender".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("Gender".into(), "genders".into()),
    ])));
    options.schema = gender_schema();
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = ReadonlyRepository::<Gender>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Gender>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Gender".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Gender".into(), "genders".into()),
        ])));
        options.schema = gender_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        let repo = ReadonlyRepository::<Gender>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for GendersRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(readonly GendersRepository, Gender, "Gender");
pub fn genders_row_repository(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<datasources::Row>> {
        let options = GendersRepository::options()?;
    ReadonlyRepository::<datasources::Row>::new(connection, options)
}
