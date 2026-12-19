use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, Enrichment, EnrichmentPropertyType, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::Category;
use super::super::schemas::category_schema;
use std::sync::Arc;

pub struct CategoriesRepository {
    pub(crate) inner: Arc<CRUDRepository<Category>>,
}

impl CategoriesRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Category".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Category".into(), "categories".into()),
        ])));
        options.schema = category_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into(), "is_enabled".into(), "is_deleted".into(), "category_id".into()];
        options.create_properties = Some(vec!["name".into(), "description".into(), "is_enabled".into(), "is_deleted".into()]);
        options.update_properties = Some(vec!["uuid".into(), "name".into(), "description".into(), "is_enabled".into(), "is_deleted".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Category".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Category".into(), "categories".into()),
        ])));
        options.schema = category_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into(), "is_enabled".into(), "is_deleted".into(), "category_id".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "name".into(), "description".into(), "is_enabled".into(), "is_deleted".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "name".into(), "description".into(), "is_enabled".into(), "is_deleted".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let mut repo = CRUDRepository::<Category>::new(Arc::clone(&connection), options)?;
        let via_parent = Arc::new(CRUDRepository::<Category>::new(Arc::clone(&connection), Self::options(Arc::clone(&connection))?)?); repo.add_enriched(Enrichment::new("parent", "category_id", "id", None, EnrichmentPropertyType::Object), via_parent, None);
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Category>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Category".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Category".into(), "categories".into()),
        ])));
        options.schema = category_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into(), "is_enabled".into(), "is_deleted".into(), "category_id".into()];
        let mut repo = ReadonlyRepository::<Category>::new(Arc::clone(&connection), options.clone())?;
        let via_parent = Arc::new(ReadonlyRepository::<Category>::new(Arc::clone(&connection), options.clone())?); repo.add_enriched(Enrichment::new("parent", "category_id", "id", None, EnrichmentPropertyType::Object), via_parent, None);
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
        let options = CategoriesRepository::options(Arc::clone(&connection))?;
        let mut repo = CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), options)?;
        let via_parent = Arc::new(CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), CategoriesRepository::options(Arc::clone(&connection))?)?); repo.add_enriched(Enrichment::new("parent", "category_id", "id", None, EnrichmentPropertyType::Object), via_parent, None);
        Ok(repo)
}
