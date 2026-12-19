use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DefaultWriteEnrichmentStrategy, DictionaryMapper, Enrichment, EnrichmentPropertyType, Association, GraphCreateEnrichmentStrategy, GraphReadonlyEnrichmentStrategy, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::ItemGraph;
use super::super::schemas::item_graph_schema;
use super::itemLinksRepository::ItemLinksRepository;
use std::sync::Arc;

pub struct ItemGraphsRepository {
    pub(crate) inner: Arc<CRUDRepository<ItemGraph>>,
    pub item_links: ItemLinksRepository,
}

impl ItemGraphsRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ItemGraph".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ItemGraph".into(), "items".into()),
        ])));
        options.schema = item_graph_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into()];
        options.create_properties = Some(vec!["name".into()]);
        options.update_properties = Some(vec!["uuid".into(), "name".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ItemGraph".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ItemGraph".into(), "items".into()),
        ])));
        options.schema = item_graph_schema();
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
        let item_links = ItemLinksRepository::new(Arc::clone(&connection))?;
        let options = Self::options(Arc::clone(&connection))?;
        let mut repo = CRUDRepository::<ItemGraph>::new(Arc::clone(&connection), options)?.with_write(Arc::new(DefaultWriteEnrichmentStrategy::new(None, None, Some(Arc::new(GraphCreateEnrichmentStrategy::new(Arc::clone(&item_links.inner) as Arc<dyn ICRUDRepository<_>>))), false)));
        let via_edges = Arc::new(CRUDRepository::<ItemGraph>::new(Arc::clone(&connection), Self::options(Arc::clone(&connection))?)?); repo.add_enriched(Enrichment::new("edges", "id", "id", None, EnrichmentPropertyType::List).linked(Association::new("from_item_id", "to_item_id")), via_edges, Some(Arc::new(GraphReadonlyEnrichmentStrategy::new(&item_links))));
        Ok(Self { inner: Arc::new(repo), item_links })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<ItemGraph>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "ItemGraph".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ItemGraph".into(), "items".into()),
        ])));
        options.schema = item_graph_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into()];
        let item_links = ItemLinksRepository::new(Arc::clone(&connection))?;
        let mut repo = ReadonlyRepository::<ItemGraph>::new(Arc::clone(&connection), options.clone())?;
        let via_edges = Arc::new(ReadonlyRepository::<ItemGraph>::new(Arc::clone(&connection), options.clone())?); repo.add_enriched(Enrichment::new("edges", "id", "id", None, EnrichmentPropertyType::List).linked(Association::new("from_item_id", "to_item_id")), via_edges, Some(Arc::new(GraphReadonlyEnrichmentStrategy::new(&item_links))));
        Ok(repo)
    }
}

impl Clone for ItemGraphsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            item_links: self.item_links.clone(),
        }
    }
}

datasources::forward_repository!(crud ItemGraphsRepository, ItemGraph, "ItemGraph");
pub fn item_graphs_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let item_links = Arc::new(super::itemLinksRepository::item_links_row_repository(Arc::clone(&connection))?);
        let options = ItemGraphsRepository::options(Arc::clone(&connection))?;
        let mut repo = CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), options)?.with_write(Arc::new(DefaultWriteEnrichmentStrategy::new(None, None, Some(Arc::new(GraphCreateEnrichmentStrategy::new(Arc::clone(&item_links) as Arc<dyn ICRUDRepository<_>>))), false)));
        let via_edges = Arc::new(CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), ItemGraphsRepository::options(Arc::clone(&connection))?)?); repo.add_enriched(Enrichment::new("edges", "id", "id", None, EnrichmentPropertyType::List).linked(Association::new("from_item_id", "to_item_id")), via_edges, Some(Arc::new(GraphReadonlyEnrichmentStrategy::new(Arc::clone(&item_links)))));
        Ok(repo)
}
