use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Result};
use super::super::Node;
use std::collections::HashMap;
use std::sync::Arc;

pub struct NodesRepository {
    pub(crate) inner: Arc<CRUDRepository<Node>>,
}

impl NodesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Node".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("Node".into(), "nodes".into()),
    ])));
    options.schema = Schema::new(HashMap::from([
        ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
        ("value".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
    ]));
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "value".into()];
    options.create_properties = Some(vec!["value".into()]);
    options.update_properties = Some(vec!["value".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<Node>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Node>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Node".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Node".into(), "nodes".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("value".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["id".into(), "value".into()];
        let repo = ReadonlyRepository::<Node>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for NodesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud NodesRepository, Node);
pub fn nodes_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = NodesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
