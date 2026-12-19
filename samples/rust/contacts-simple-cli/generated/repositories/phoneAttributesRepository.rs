use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::PhoneAttribute;
use super::super::schemas::phone_attribute_schema;
use std::sync::Arc;

pub struct PhoneAttributesRepository {
    pub(crate) inner: Arc<CRUDRepository<PhoneAttribute>>,
}

impl PhoneAttributesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "PhoneAttribute".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("PhoneAttribute".into(), "phone_attributes".into()),
    ])));
    options.schema = phone_attribute_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "phone_id".into(), "key".into(), "value".into()];
    options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "phone_id".into(), "key".into(), "value".into()]);
    options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "phone_id".into(), "key".into(), "value".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<PhoneAttribute>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<PhoneAttribute>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "PhoneAttribute".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("PhoneAttribute".into(), "phone_attributes".into()),
        ])));
        options.schema = phone_attribute_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "phone_id".into(), "key".into(), "value".into()];
        let repo = ReadonlyRepository::<PhoneAttribute>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for PhoneAttributesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud PhoneAttributesRepository, PhoneAttribute, "PhoneAttribute");
pub fn phone_attributes_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = PhoneAttributesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
