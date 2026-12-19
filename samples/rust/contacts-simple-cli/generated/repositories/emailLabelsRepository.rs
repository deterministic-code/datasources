use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::EmailLabel;
use super::super::schemas::email_label_schema;
use std::sync::Arc;

pub struct EmailLabelsRepository {
    pub(crate) inner: Arc<CRUDRepository<EmailLabel>>,
}

impl EmailLabelsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "EmailLabel".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("EmailLabel".into(), "email_labels".into()),
    ])));
    options.schema = email_label_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "email_id".into(), "label_id".into()];
    options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "email_id".into(), "label_id".into()]);
    options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "email_id".into(), "label_id".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<EmailLabel>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<EmailLabel>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "EmailLabel".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("EmailLabel".into(), "email_labels".into()),
        ])));
        options.schema = email_label_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "email_id".into(), "label_id".into()];
        let repo = ReadonlyRepository::<EmailLabel>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for EmailLabelsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud EmailLabelsRepository, EmailLabel, "EmailLabel");
pub fn email_labels_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = EmailLabelsRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
