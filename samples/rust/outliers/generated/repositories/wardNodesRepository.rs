use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::WardNode;
use super::super::schemas::ward_node_schema;
use std::sync::Arc;

pub struct WardNodesRepository {
    pub(crate) inner: Arc<CRUDRepository<WardNode>>,
}

impl WardNodesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "WardNode".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("WardNode".into(), "ward_nodes".into()),
    ])));
    options.schema = ward_node_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "parent_region_id".into(), "parent_ward_id".into(), "name".into()];
    options.create_properties = Some(vec!["parent_region_id".into(), "parent_ward_id".into(), "name".into()]);
    options.update_properties = Some(vec!["parent_region_id".into(), "parent_ward_id".into(), "name".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<WardNode>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<WardNode>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "WardNode".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("WardNode".into(), "ward_nodes".into()),
        ])));
        options.schema = ward_node_schema();
        options.read_properties = vec!["id".into(), "parent_region_id".into(), "parent_ward_id".into(), "name".into()];
        let repo = ReadonlyRepository::<WardNode>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for WardNodesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud WardNodesRepository, WardNode, "WardNode");
pub fn ward_nodes_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = WardNodesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
