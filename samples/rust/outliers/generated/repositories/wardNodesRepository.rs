use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Result};
use super::super::WardNode;
use std::collections::HashMap;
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
    options.schema = Schema::new(HashMap::from([
        ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
        ("parent_region_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: false }),
        ("parent_ward_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: false }),
        ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
    ]));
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
        options.schema = Schema::new(HashMap::from([
            ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("parent_region_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: false }),
            ("parent_ward_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: false }),
            ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ]));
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

datasources::forward_repository!(crud WardNodesRepository, WardNode);
pub fn ward_nodes_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = WardNodesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
