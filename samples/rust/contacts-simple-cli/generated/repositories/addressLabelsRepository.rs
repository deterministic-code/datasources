use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::AddressLabel;
use super::super::schemas::address_label_schema;
use std::sync::Arc;

pub struct AddressLabelsRepository {
    pub(crate) inner: Arc<CRUDRepository<AddressLabel>>,
}

impl AddressLabelsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "AddressLabel".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("AddressLabel".into(), "address_labels".into()),
    ])));
    options.schema = address_label_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "address_id".into(), "label_id".into()];
    options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "address_id".into(), "label_id".into()]);
    options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "address_id".into(), "label_id".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<AddressLabel>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<AddressLabel>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "AddressLabel".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("AddressLabel".into(), "address_labels".into()),
        ])));
        options.schema = address_label_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "address_id".into(), "label_id".into()];
        let repo = ReadonlyRepository::<AddressLabel>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for AddressLabelsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud AddressLabelsRepository, AddressLabel, "AddressLabel");
pub fn address_labels_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = AddressLabelsRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
