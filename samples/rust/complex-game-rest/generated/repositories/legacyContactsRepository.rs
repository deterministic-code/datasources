use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::LegacyContact;
use super::super::schemas::legacy_contact_schema;
use std::sync::Arc;

pub struct LegacyContactsRepository {
    pub(crate) inner: Arc<CRUDRepository<LegacyContact>>,
}

impl LegacyContactsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "LegacyContact".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("LegacyContact".into(), "legacy_contacts".into()),
    ])));
    options.schema = legacy_contact_schema();
    options.ids = vec![];
    options.read_properties = vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()];
    options.create_properties = Some(vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()]);
    options.update_properties = Some(vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<LegacyContact>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<LegacyContact>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "LegacyContact".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("LegacyContact".into(), "legacy_contacts".into()),
        ])));
        options.schema = legacy_contact_schema();
        options.read_properties = vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()];
        let repo = ReadonlyRepository::<LegacyContact>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for LegacyContactsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud LegacyContactsRepository, LegacyContact, "LegacyContact");
pub fn legacy_contacts_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = LegacyContactsRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
