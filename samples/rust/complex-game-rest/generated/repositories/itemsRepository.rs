use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::Item;
use super::super::schemas::items_schema;
use std::sync::Arc;

pub struct ItemsRepository {
    pub(crate) inner: Arc<CRUDRepository<Item>>,
}

impl ItemsRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Item".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Item".into(), "items".into()),
        ])));
        options.schema = items_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into()];
        options.create_properties = Some(vec!["name".into()]);
        options.update_properties = Some(vec!["uuid".into(), "name".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Item".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Item".into(), "items".into()),
        ])));
        options.schema = items_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "name".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "name".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<Item>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Item>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Item".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Item".into(), "items".into()),
        ])));
        options.schema = items_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into()];
        let repo = ReadonlyRepository::<Item>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for ItemsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud ItemsRepository, Item, "Item");
pub fn items_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = ItemsRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
