use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Result};
use super::super::Category;
use std::collections::HashMap;
use std::sync::Arc;

pub struct CategoriesRepository {
    pub(crate) inner: Arc<CRUDRepository<Category>>,
}

impl CategoriesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Category".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("Category".into(), "categories".into()),
    ])));
    options.schema = Schema::new(HashMap::from([
        ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
        ("parent_category_id".into(), SchemaColumn { type_name: "integer".into(), nullable: true, has_default: false, is_id: false }),
        ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
    ]));
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "parent_category_id".into(), "name".into()];
    options.create_properties = Some(vec!["parent_category_id".into(), "name".into()]);
    options.update_properties = Some(vec!["parent_category_id".into(), "name".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<Category>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Category>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Category".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Category".into(), "categories".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("parent_category_id".into(), SchemaColumn { type_name: "integer".into(), nullable: true, has_default: false, is_id: false }),
            ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["id".into(), "parent_category_id".into(), "name".into()];
        let repo = ReadonlyRepository::<Category>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for CategoriesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud CategoriesRepository, Category);
pub fn categories_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = CategoriesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
