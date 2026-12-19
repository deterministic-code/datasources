use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::RegionCategory;
use super::super::schemas::region_category_schema;
use std::sync::Arc;

pub struct RegionCategoriesRepository {
    pub(crate) inner: Arc<CRUDRepository<RegionCategory>>,
}

impl RegionCategoriesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "RegionCategory".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("RegionCategory".into(), "region_categories".into()),
    ])));
    options.schema = region_category_schema();
    options.ids = vec!["region_id".into(), "category_id".into()];
    options.read_properties = vec!["region_id".into(), "category_id".into(), "parent_region_id".into(), "parent_category_id".into(), "name".into()];
    options.create_properties = Some(vec!["region_id".into(), "category_id".into(), "parent_region_id".into(), "parent_category_id".into(), "name".into()]);
    options.update_properties = Some(vec!["region_id".into(), "category_id".into(), "parent_region_id".into(), "parent_category_id".into(), "name".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<RegionCategory>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<RegionCategory>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "RegionCategory".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("RegionCategory".into(), "region_categories".into()),
        ])));
        options.schema = region_category_schema();
        options.read_properties = vec!["region_id".into(), "category_id".into(), "parent_region_id".into(), "parent_category_id".into(), "name".into()];
        let repo = ReadonlyRepository::<RegionCategory>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for RegionCategoriesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud RegionCategoriesRepository, RegionCategory, "RegionCategory");
pub fn region_categories_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = RegionCategoriesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
