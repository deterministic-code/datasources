use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, Enrichment, EnrichmentPropertyType, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Result};
use super::super::WardView;
use super::wardAliasesRepository::WardAliasesRepository;
use super::wardSettingsRepository::WardSettingsRepository;
use super::wardNodesRepository::WardNodesRepository;
use std::collections::HashMap;
use std::sync::Arc;

pub struct WardViewsRepository {
    pub(crate) inner: Arc<CRUDRepository<WardView>>,
    pub ward_alias: WardAliasesRepository,
    pub ward_setting: WardSettingsRepository,
    pub ward_node: WardNodesRepository,
}

impl WardViewsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "WardView".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("WardView".into(), "wards".into()),
    ])));
    options.schema = Schema::new(HashMap::from([
        ("region_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
        ("ward_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
        ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
    ]));
    options.ids = vec!["region_id".into(), "ward_id".into()];
    options.read_properties = vec!["region_id".into(), "ward_id".into(), "name".into()];
    options.create_properties = Some(vec!["region_id".into(), "ward_id".into(), "name".into()]);
    options.update_properties = Some(vec!["region_id".into(), "ward_id".into(), "name".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let ward_alias = WardAliasesRepository::new(Arc::clone(&connection))?;
        let ward_setting = WardSettingsRepository::new(Arc::clone(&connection))?;
        let ward_node = WardNodesRepository::new(Arc::clone(&connection))?;
        let options = Self::options()?;
        let mut repo = CRUDRepository::<WardView>::new(Arc::clone(&connection), options)?;
        repo.add_enriched(Enrichment::new("aliases", "region_id", "parent_region_id", None, EnrichmentPropertyType::List).with_keys(&[("region_id", "parent_region_id"), ("ward_id", "parent_ward_id")]), &ward_alias, None);
        repo.add_enriched(Enrichment::new("settings", "region_id", "parent_region_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("name").with_keys(&[("region_id", "parent_region_id"), ("ward_id", "parent_ward_id")]), &ward_setting, None);
        repo.add_enriched(Enrichment::new("nodes", "region_id", "parent_region_id", None, EnrichmentPropertyType::List).with_keys(&[("region_id", "parent_region_id"), ("ward_id", "parent_ward_id")]), &ward_node, None);
        Ok(Self { inner: Arc::new(repo), ward_alias, ward_setting, ward_node })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<WardView>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "WardView".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("WardView".into(), "wards".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("region_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("ward_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["region_id".into(), "ward_id".into(), "name".into()];
        let ward_alias = WardAliasesRepository::new(Arc::clone(&connection))?;
        let ward_setting = WardSettingsRepository::new(Arc::clone(&connection))?;
        let ward_node = WardNodesRepository::new(Arc::clone(&connection))?;
        let mut repo = ReadonlyRepository::<WardView>::new(connection, options.clone())?;
        repo.add_enriched(Enrichment::new("aliases", "region_id", "parent_region_id", None, EnrichmentPropertyType::List).with_keys(&[("region_id", "parent_region_id"), ("ward_id", "parent_ward_id")]), &ward_alias, None);
        repo.add_enriched(Enrichment::new("settings", "region_id", "parent_region_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("name").with_keys(&[("region_id", "parent_region_id"), ("ward_id", "parent_ward_id")]), &ward_setting, None);
        repo.add_enriched(Enrichment::new("nodes", "region_id", "parent_region_id", None, EnrichmentPropertyType::List).with_keys(&[("region_id", "parent_region_id"), ("ward_id", "parent_ward_id")]), &ward_node, None);
        Ok(repo)
    }
}

impl Clone for WardViewsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            ward_alias: self.ward_alias.clone(),
            ward_setting: self.ward_setting.clone(),
            ward_node: self.ward_node.clone(),
        }
    }
}

datasources::forward_repository!(crud WardViewsRepository, WardView);
pub fn ward_views_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let ward_alias = Arc::new(super::wardAliasesRepository::ward_aliases_row_repository(Arc::clone(&connection))?);
        let ward_setting = Arc::new(super::wardSettingsRepository::ward_settings_row_repository(Arc::clone(&connection))?);
        let ward_node = Arc::new(super::wardNodesRepository::ward_nodes_row_repository(Arc::clone(&connection))?);
        let options = WardViewsRepository::options()?;
        let mut repo = CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), options)?;
        repo.add_enriched(Enrichment::new("aliases", "region_id", "parent_region_id", None, EnrichmentPropertyType::List).with_keys(&[("region_id", "parent_region_id"), ("ward_id", "parent_ward_id")]), Arc::clone(&ward_alias), None);
        repo.add_enriched(Enrichment::new("settings", "region_id", "parent_region_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("name").with_keys(&[("region_id", "parent_region_id"), ("ward_id", "parent_ward_id")]), Arc::clone(&ward_setting), None);
        repo.add_enriched(Enrichment::new("nodes", "region_id", "parent_region_id", None, EnrichmentPropertyType::List).with_keys(&[("region_id", "parent_region_id"), ("ward_id", "parent_ward_id")]), Arc::clone(&ward_node), None);
        Ok(repo)
}
