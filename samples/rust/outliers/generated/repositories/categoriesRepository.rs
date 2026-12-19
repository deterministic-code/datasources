use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::Category;
use super::super::schemas::category_schema;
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
    options.schema = category_schema();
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
        options.schema = category_schema();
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

datasources::forward_repository!(crud CategoriesRepository, Category, "Category");
pub fn categories_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = CategoriesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
