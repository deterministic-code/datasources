use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DefaultWriteEnrichmentStrategy, DictionaryMapper, Enrichment, EnrichmentPropertyType, TreeCreateEnrichmentStrategy, TreeReadonlyEnrichmentStrategy, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Result};
use super::super::CategoryTree;
use std::collections::HashMap;
use std::sync::Arc;

pub struct CategoryTreesRepository {
    pub(crate) inner: Arc<CRUDRepository<CategoryTree>>,
}

impl CategoryTreesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "CategoryTree".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("CategoryTree".into(), "categories".into()),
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
        let mut repo = CRUDRepository::<CategoryTree>::new(Arc::clone(&connection), options)?.with_write(Arc::new(DefaultWriteEnrichmentStrategy::new(None, None, Some(Arc::new(TreeCreateEnrichmentStrategy::new())), false)));
        let via_children = Arc::new(CRUDRepository::<CategoryTree>::new(Arc::clone(&connection), Self::options()?)?); repo.add_enriched(Enrichment::new("children", "id", "parent_category_id", None, EnrichmentPropertyType::List), via_children, Some(Arc::new(TreeReadonlyEnrichmentStrategy)));
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<CategoryTree>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "CategoryTree".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("CategoryTree".into(), "categories".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("parent_category_id".into(), SchemaColumn { type_name: "integer".into(), nullable: true, has_default: false, is_id: false }),
            ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["id".into(), "parent_category_id".into(), "name".into()];
        let mut repo = ReadonlyRepository::<CategoryTree>::new(Arc::clone(&connection), options.clone())?;
        let via_children = Arc::new(ReadonlyRepository::<CategoryTree>::new(Arc::clone(&connection), options.clone())?); repo.add_enriched(Enrichment::new("children", "id", "parent_category_id", None, EnrichmentPropertyType::List), via_children, Some(Arc::new(TreeReadonlyEnrichmentStrategy)));
        Ok(repo)
    }
}

impl Clone for CategoryTreesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud CategoryTreesRepository, CategoryTree);
pub fn category_trees_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = CategoryTreesRepository::options()?;
        let mut repo = CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), options)?.with_write(Arc::new(DefaultWriteEnrichmentStrategy::new(None, None, Some(Arc::new(TreeCreateEnrichmentStrategy::new())), false)));
        let via_children = Arc::new(CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), CategoryTreesRepository::options()?)?); repo.add_enriched(Enrichment::new("children", "id", "parent_category_id", None, EnrichmentPropertyType::List), via_children, Some(Arc::new(TreeReadonlyEnrichmentStrategy)));
        Ok(repo)
}
