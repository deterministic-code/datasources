use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Result};
use super::super::NodeEdge;
use std::collections::HashMap;
use std::sync::Arc;

pub struct NodeEdgesRepository {
    pub(crate) inner: Arc<CRUDRepository<NodeEdge>>,
}

impl NodeEdgesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "NodeEdge".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("NodeEdge".into(), "node_edges".into()),
    ])));
    options.schema = Schema::new(HashMap::from([
        ("from_node_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: false }),
        ("to_node_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: false }),
    ]));
    options.ids = vec![];
    options.read_properties = vec!["from_node_id".into(), "to_node_id".into()];
    options.create_properties = Some(vec!["from_node_id".into(), "to_node_id".into()]);
    options.update_properties = Some(vec!["from_node_id".into(), "to_node_id".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<NodeEdge>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<NodeEdge>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "NodeEdge".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("NodeEdge".into(), "node_edges".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("from_node_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: false }),
            ("to_node_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["from_node_id".into(), "to_node_id".into()];
        let repo = ReadonlyRepository::<NodeEdge>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for NodeEdgesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud NodeEdgesRepository, NodeEdge);
pub fn node_edges_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = NodeEdgesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
