use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::Label;
use super::super::schemas::label_schema;
use std::sync::Arc;

pub struct LabelsRepository {
    pub(crate) inner: Arc<CRUDRepository<Label>>,
}

impl LabelsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Label".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("Label".into(), "labels".into()),
    ])));
    options.schema = label_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
    options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()]);
    options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<Label>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Label>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Label".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Label".into(), "labels".into()),
        ])));
        options.schema = label_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into()];
        let repo = ReadonlyRepository::<Label>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for LabelsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud LabelsRepository, Label, "Label");
pub fn labels_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = LabelsRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
