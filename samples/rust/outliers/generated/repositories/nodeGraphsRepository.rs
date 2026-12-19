use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DefaultWriteEnrichmentStrategy, DictionaryMapper, Enrichment, EnrichmentPropertyType, Association, GraphCreateEnrichmentStrategy, GraphReadonlyEnrichmentStrategy, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::NodeGraph;
use super::super::schemas::node_graph_schema;
use super::nodeEdgesRepository::NodeEdgesRepository;
use std::sync::Arc;

pub struct NodeGraphsRepository {
    pub(crate) inner: Arc<CRUDRepository<NodeGraph>>,
    pub node_edge: NodeEdgesRepository,
}

impl NodeGraphsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "NodeGraph".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("NodeGraph".into(), "nodes".into()),
    ])));
    options.schema = node_graph_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "value".into()];
    options.create_properties = Some(vec!["value".into()]);
    options.update_properties = Some(vec!["value".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let node_edge = NodeEdgesRepository::new(Arc::clone(&connection))?;
        let options = Self::options()?;
        let mut repo = CRUDRepository::<NodeGraph>::new(Arc::clone(&connection), options)?.with_write(Arc::new(DefaultWriteEnrichmentStrategy::new(None, None, Some(Arc::new(GraphCreateEnrichmentStrategy::new(Arc::clone(&node_edge.inner) as Arc<dyn ICRUDRepository<_>>))), false)));
        let via_edges = Arc::new(CRUDRepository::<NodeGraph>::new(Arc::clone(&connection), Self::options()?)?); repo.add_enriched(Enrichment::new("edges", "id", "id", None, EnrichmentPropertyType::List).linked(Association::new("from_node_id", "to_node_id")), via_edges, Some(Arc::new(GraphReadonlyEnrichmentStrategy::new(&node_edge))));
        Ok(Self { inner: Arc::new(repo), node_edge })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<NodeGraph>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "NodeGraph".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("NodeGraph".into(), "nodes".into()),
        ])));
        options.schema = node_graph_schema();
        options.read_properties = vec!["id".into(), "value".into()];
        let node_edge = NodeEdgesRepository::new(Arc::clone(&connection))?;
        let mut repo = ReadonlyRepository::<NodeGraph>::new(Arc::clone(&connection), options.clone())?;
        let via_edges = Arc::new(ReadonlyRepository::<NodeGraph>::new(Arc::clone(&connection), options.clone())?); repo.add_enriched(Enrichment::new("edges", "id", "id", None, EnrichmentPropertyType::List).linked(Association::new("from_node_id", "to_node_id")), via_edges, Some(Arc::new(GraphReadonlyEnrichmentStrategy::new(&node_edge))));
        Ok(repo)
    }
}

impl Clone for NodeGraphsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            node_edge: self.node_edge.clone(),
        }
    }
}

datasources::forward_repository!(crud NodeGraphsRepository, NodeGraph, "NodeGraph");
pub fn node_graphs_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let node_edge = Arc::new(super::nodeEdgesRepository::node_edges_row_repository(Arc::clone(&connection))?);
        let options = NodeGraphsRepository::options()?;
        let mut repo = CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), options)?.with_write(Arc::new(DefaultWriteEnrichmentStrategy::new(None, None, Some(Arc::new(GraphCreateEnrichmentStrategy::new(Arc::clone(&node_edge) as Arc<dyn ICRUDRepository<_>>))), false)));
        let via_edges = Arc::new(CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), NodeGraphsRepository::options()?)?); repo.add_enriched(Enrichment::new("edges", "id", "id", None, EnrichmentPropertyType::List).linked(Association::new("from_node_id", "to_node_id")), via_edges, Some(Arc::new(GraphReadonlyEnrichmentStrategy::new(Arc::clone(&node_edge)))));
        Ok(repo)
}
