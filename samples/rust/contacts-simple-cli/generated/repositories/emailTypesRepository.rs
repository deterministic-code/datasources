use datasources::{Connection, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::EmailType;
use super::super::schemas::email_type_schema;
use std::sync::Arc;

pub struct EmailTypesRepository {
    pub(crate) inner: Arc<ReadonlyRepository<EmailType>>,
}

impl EmailTypesRepository {
    pub fn options() -> Result<ReadonlyRepositoryMappingOptions> {
    let mut options = ReadonlyRepositoryMappingOptions::default();
    options.entity = "EmailType".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("EmailType".into(), "email_types".into()),
    ])));
    options.schema = email_type_schema();
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = ReadonlyRepository::<EmailType>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<EmailType>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "EmailType".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("EmailType".into(), "email_types".into()),
        ])));
        options.schema = email_type_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        let repo = ReadonlyRepository::<EmailType>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for EmailTypesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(readonly EmailTypesRepository, EmailType, "EmailType");
pub fn email_types_row_repository(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<datasources::Row>> {
        let options = EmailTypesRepository::options()?;
    ReadonlyRepository::<datasources::Row>::new(connection, options)
}
