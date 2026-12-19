use datasources::{Connection, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::AddressType;
use super::super::schemas::address_type_schema;
use std::sync::Arc;

pub struct AddressTypesRepository {
    pub(crate) inner: Arc<ReadonlyRepository<AddressType>>,
}

impl AddressTypesRepository {
    pub fn options() -> Result<ReadonlyRepositoryMappingOptions> {
    let mut options = ReadonlyRepositoryMappingOptions::default();
    options.entity = "AddressType".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("AddressType".into(), "address_types".into()),
    ])));
    options.schema = address_type_schema();
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = ReadonlyRepository::<AddressType>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<AddressType>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "AddressType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("AddressType".into(), "address_types".into()),
        ])));
        options.schema = address_type_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        let repo = ReadonlyRepository::<AddressType>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for AddressTypesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(readonly AddressTypesRepository, AddressType, "AddressType");
pub fn address_types_row_repository(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<datasources::Row>> {
        let options = AddressTypesRepository::options()?;
    ReadonlyRepository::<datasources::Row>::new(connection, options)
}
