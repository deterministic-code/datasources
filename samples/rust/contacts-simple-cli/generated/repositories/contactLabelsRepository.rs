use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::ContactLabel;
use super::super::schemas::contact_label_schema;
use std::sync::Arc;

pub struct ContactLabelsRepository {
    pub(crate) inner: Arc<CRUDRepository<ContactLabel>>,
}

impl ContactLabelsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "ContactLabel".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("ContactLabel".into(), "contact_labels".into()),
    ])));
    options.schema = contact_label_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "label_id".into()];
    options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "label_id".into()]);
    options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "label_id".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<ContactLabel>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<ContactLabel>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "ContactLabel".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactLabel".into(), "contact_labels".into()),
        ])));
        options.schema = contact_label_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "label_id".into()];
        let repo = ReadonlyRepository::<ContactLabel>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for ContactLabelsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud ContactLabelsRepository, ContactLabel, "ContactLabel");
pub fn contact_labels_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = ContactLabelsRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
