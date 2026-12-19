use datasources::{Connection, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::PhoneType;
use super::super::schemas::phone_type_schema;
use std::sync::Arc;

pub struct PhoneTypesRepository {
    pub(crate) inner: Arc<ReadonlyRepository<PhoneType>>,
}

impl PhoneTypesRepository {
    pub fn options() -> Result<ReadonlyRepositoryMappingOptions> {
    let mut options = ReadonlyRepositoryMappingOptions::default();
    options.entity = "PhoneType".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("PhoneType".into(), "phone_types".into()),
    ])));
    options.schema = phone_type_schema();
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = ReadonlyRepository::<PhoneType>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<PhoneType>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "PhoneType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("PhoneType".into(), "phone_types".into()),
        ])));
        options.schema = phone_type_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        let repo = ReadonlyRepository::<PhoneType>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for PhoneTypesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(readonly PhoneTypesRepository, PhoneType, "PhoneType");
pub fn phone_types_row_repository(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<datasources::Row>> {
        let options = PhoneTypesRepository::options()?;
    ReadonlyRepository::<datasources::Row>::new(connection, options)
}
