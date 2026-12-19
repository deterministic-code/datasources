use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::ContactAttribute;
use super::super::schemas::contact_attribute_schema;
use std::sync::Arc;

pub struct ContactAttributesRepository {
    pub(crate) inner: Arc<CRUDRepository<ContactAttribute>>,
}

impl ContactAttributesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "ContactAttribute".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("ContactAttribute".into(), "contact_attributes".into()),
    ])));
    options.schema = contact_attribute_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()];
    options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()]);
    options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<ContactAttribute>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<ContactAttribute>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "ContactAttribute".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactAttribute".into(), "contact_attributes".into()),
        ])));
        options.schema = contact_attribute_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "value".into()];
        let repo = ReadonlyRepository::<ContactAttribute>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for ContactAttributesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud ContactAttributesRepository, ContactAttribute, "ContactAttribute");
pub fn contact_attributes_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = ContactAttributesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
