use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Result};
use super::super::BadgeNode;
use std::collections::HashMap;
use std::sync::Arc;

pub struct BadgeNodesRepository {
    pub(crate) inner: Arc<CRUDRepository<BadgeNode>>,
}

impl BadgeNodesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "BadgeNode".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("BadgeNode".into(), "badge_nodes".into()),
    ])));
    options.schema = Schema::new(HashMap::from([
        ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
        ("parent_badge_id".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: false, is_id: false }),
        ("parent_code".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
    ]));
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "parent_badge_id".into(), "parent_code".into(), "name".into()];
    options.create_properties = Some(vec!["parent_badge_id".into(), "parent_code".into(), "name".into()]);
    options.update_properties = Some(vec!["parent_badge_id".into(), "parent_code".into(), "name".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<BadgeNode>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<BadgeNode>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "BadgeNode".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("BadgeNode".into(), "badge_nodes".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("parent_badge_id".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: false, is_id: false }),
            ("parent_code".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["id".into(), "parent_badge_id".into(), "parent_code".into(), "name".into()];
        let repo = ReadonlyRepository::<BadgeNode>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for BadgeNodesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud BadgeNodesRepository, BadgeNode);
pub fn badge_nodes_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = BadgeNodesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
