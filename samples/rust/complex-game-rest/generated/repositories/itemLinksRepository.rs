use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::ItemLink;
use super::super::schemas::item_links_schema;
use std::sync::Arc;

pub struct ItemLinksRepository {
    pub(crate) inner: Arc<CRUDRepository<ItemLink>>,
}

impl ItemLinksRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ItemLink".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ItemLink".into(), "item_links".into()),
        ])));
        options.schema = item_links_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "from_item_id".into(), "to_item_id".into()];
        options.create_properties = Some(vec!["from_item_id".into(), "to_item_id".into()]);
        options.update_properties = Some(vec!["uuid".into(), "from_item_id".into(), "to_item_id".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ItemLink".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ItemLink".into(), "item_links".into()),
        ])));
        options.schema = item_links_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "from_item_id".into(), "to_item_id".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "from_item_id".into(), "to_item_id".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "from_item_id".into(), "to_item_id".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<ItemLink>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<ItemLink>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "ItemLink".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ItemLink".into(), "item_links".into()),
        ])));
        options.schema = item_links_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "from_item_id".into(), "to_item_id".into()];
        let repo = ReadonlyRepository::<ItemLink>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for ItemLinksRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud ItemLinksRepository, ItemLink, "ItemLink");
pub fn item_links_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = ItemLinksRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
