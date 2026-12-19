use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::ContactPreference;
use super::super::schemas::contact_preferences_schema;
use std::sync::Arc;

pub struct ContactPreferencesRepository {
    pub(crate) inner: Arc<CRUDRepository<ContactPreference>>,
}

impl ContactPreferencesRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactPreference".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactPreference".into(), "contact_preferences".into()),
        ])));
        options.schema = contact_preferences_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "locale".into(), "timezone".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "locale".into(), "timezone".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "locale".into(), "timezone".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactPreference".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactPreference".into(), "contact_preferences".into()),
        ])));
        options.schema = contact_preferences_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "locale".into(), "timezone".into()];
        options.create_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "key".into(), "locale".into(), "timezone".into()]);
        options.update_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "key".into(), "locale".into(), "timezone".into()]);
        options
    })
    .add_for("mysql", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactPreference".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactPreference".into(), "contact_preferences".into()),
        ])));
        options.schema = contact_preferences_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "locale".into(), "timezone".into()];
        options.create_properties = Some(vec!["contact_id".into(), "key".into(), "locale".into(), "timezone".into()]);
        options.update_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "key".into(), "locale".into(), "timezone".into()]);
        options
    })
    .add_for("postgres", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactPreference".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactPreference".into(), "contact_preferences".into()),
        ])));
        options.schema = contact_preferences_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "locale".into(), "timezone".into()];
        options.create_properties = Some(vec!["contact_id".into(), "key".into(), "locale".into(), "timezone".into()]);
        options.update_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "key".into(), "locale".into(), "timezone".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<ContactPreference>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<ContactPreference>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "ContactPreference".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactPreference".into(), "contact_preferences".into()),
        ])));
        options.schema = contact_preferences_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "key".into(), "locale".into(), "timezone".into()];
        let repo = ReadonlyRepository::<ContactPreference>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for ContactPreferencesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud ContactPreferencesRepository, ContactPreference, "ContactPreference");
pub fn contact_preferences_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = ContactPreferencesRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
