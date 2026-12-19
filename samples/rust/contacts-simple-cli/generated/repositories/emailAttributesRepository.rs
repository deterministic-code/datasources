use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::EmailAttribute;
use super::super::schemas::email_attribute_schema;
use std::sync::Arc;

pub struct EmailAttributesRepository {
    pub(crate) inner: Arc<CRUDRepository<EmailAttribute>>,
}

impl EmailAttributesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "EmailAttribute".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("EmailAttribute".into(), "email_attributes".into()),
    ])));
    options.schema = email_attribute_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "email_id".into(), "key".into(), "value".into()];
    options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "email_id".into(), "key".into(), "value".into()]);
    options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "email_id".into(), "key".into(), "value".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<EmailAttribute>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<EmailAttribute>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "EmailAttribute".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("EmailAttribute".into(), "email_attributes".into()),
        ])));
        options.schema = email_attribute_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "email_id".into(), "key".into(), "value".into()];
        let repo = ReadonlyRepository::<EmailAttribute>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for EmailAttributesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud EmailAttributesRepository, EmailAttribute, "EmailAttribute");
pub fn email_attributes_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = EmailAttributesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
