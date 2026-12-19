use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::AddressAttribute;
use super::super::schemas::address_attribute_schema;
use std::sync::Arc;

pub struct AddressAttributesRepository {
    pub(crate) inner: Arc<CRUDRepository<AddressAttribute>>,
}

impl AddressAttributesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "AddressAttribute".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("AddressAttribute".into(), "address_attributes".into()),
    ])));
    options.schema = address_attribute_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "address_id".into(), "key".into(), "value".into()];
    options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "address_id".into(), "key".into(), "value".into()]);
    options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "address_id".into(), "key".into(), "value".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<AddressAttribute>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<AddressAttribute>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "AddressAttribute".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("AddressAttribute".into(), "address_attributes".into()),
        ])));
        options.schema = address_attribute_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "address_id".into(), "key".into(), "value".into()];
        let repo = ReadonlyRepository::<AddressAttribute>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for AddressAttributesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud AddressAttributesRepository, AddressAttribute, "AddressAttribute");
pub fn address_attributes_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = AddressAttributesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
