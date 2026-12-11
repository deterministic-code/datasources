use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, Enrichment, EnrichmentPropertyType, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Result};
use super::super::BadgeView;
use super::badgeAliasesRepository::BadgeAliasesRepository;
use super::badgeSettingsRepository::BadgeSettingsRepository;
use super::badgeNodesRepository::BadgeNodesRepository;
use std::collections::HashMap;
use std::sync::Arc;

pub struct BadgeViewsRepository {
    pub(crate) inner: Arc<CRUDRepository<BadgeView>>,
    pub badge_alias: BadgeAliasesRepository,
    pub badge_setting: BadgeSettingsRepository,
    pub badge_node: BadgeNodesRepository,
}

impl BadgeViewsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "BadgeView".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("BadgeView".into(), "badges".into()),
    ])));
    options.schema = Schema::new(HashMap::from([
        ("badge_id".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: false, is_id: true }),
        ("code".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: true }),
        ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
    ]));
    options.ids = vec!["badge_id".into(), "code".into()];
    options.read_properties = vec!["badge_id".into(), "code".into(), "name".into()];
    options.create_properties = Some(vec!["badge_id".into(), "code".into(), "name".into()]);
    options.update_properties = Some(vec!["badge_id".into(), "code".into(), "name".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let badge_alias = BadgeAliasesRepository::new(Arc::clone(&connection))?;
        let badge_setting = BadgeSettingsRepository::new(Arc::clone(&connection))?;
        let badge_node = BadgeNodesRepository::new(Arc::clone(&connection))?;
        let options = Self::options()?;
        let mut repo = CRUDRepository::<BadgeView>::new(Arc::clone(&connection), options)?;
        repo.add_enriched(Enrichment::new("aliases", "badge_id", "parent_badge_id", None, EnrichmentPropertyType::List).with_keys(&[("badge_id", "parent_badge_id"), ("code", "parent_code")]), &badge_alias, None);
        repo.add_enriched(Enrichment::new("settings", "badge_id", "parent_badge_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("name").with_keys(&[("badge_id", "parent_badge_id"), ("code", "parent_code")]), &badge_setting, None);
        repo.add_enriched(Enrichment::new("nodes", "badge_id", "parent_badge_id", None, EnrichmentPropertyType::List).with_keys(&[("badge_id", "parent_badge_id"), ("code", "parent_code")]), &badge_node, None);
        Ok(Self { inner: Arc::new(repo), badge_alias, badge_setting, badge_node })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<BadgeView>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "BadgeView".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("BadgeView".into(), "badges".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("badge_id".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: false, is_id: true }),
            ("code".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: true }),
            ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["badge_id".into(), "code".into(), "name".into()];
        let badge_alias = BadgeAliasesRepository::new(Arc::clone(&connection))?;
        let badge_setting = BadgeSettingsRepository::new(Arc::clone(&connection))?;
        let badge_node = BadgeNodesRepository::new(Arc::clone(&connection))?;
        let mut repo = ReadonlyRepository::<BadgeView>::new(connection, options.clone())?;
        repo.add_enriched(Enrichment::new("aliases", "badge_id", "parent_badge_id", None, EnrichmentPropertyType::List).with_keys(&[("badge_id", "parent_badge_id"), ("code", "parent_code")]), &badge_alias, None);
        repo.add_enriched(Enrichment::new("settings", "badge_id", "parent_badge_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("name").with_keys(&[("badge_id", "parent_badge_id"), ("code", "parent_code")]), &badge_setting, None);
        repo.add_enriched(Enrichment::new("nodes", "badge_id", "parent_badge_id", None, EnrichmentPropertyType::List).with_keys(&[("badge_id", "parent_badge_id"), ("code", "parent_code")]), &badge_node, None);
        Ok(repo)
    }
}

impl Clone for BadgeViewsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            badge_alias: self.badge_alias.clone(),
            badge_setting: self.badge_setting.clone(),
            badge_node: self.badge_node.clone(),
        }
    }
}

datasources::forward_repository!(crud BadgeViewsRepository, BadgeView);
pub fn badge_views_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let badge_alias = Arc::new(super::badgeAliasesRepository::badge_aliases_row_repository(Arc::clone(&connection))?);
        let badge_setting = Arc::new(super::badgeSettingsRepository::badge_settings_row_repository(Arc::clone(&connection))?);
        let badge_node = Arc::new(super::badgeNodesRepository::badge_nodes_row_repository(Arc::clone(&connection))?);
        let options = BadgeViewsRepository::options()?;
        let mut repo = CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), options)?;
        repo.add_enriched(Enrichment::new("aliases", "badge_id", "parent_badge_id", None, EnrichmentPropertyType::List).with_keys(&[("badge_id", "parent_badge_id"), ("code", "parent_code")]), Arc::clone(&badge_alias), None);
        repo.add_enriched(Enrichment::new("settings", "badge_id", "parent_badge_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("name").with_keys(&[("badge_id", "parent_badge_id"), ("code", "parent_code")]), Arc::clone(&badge_setting), None);
        repo.add_enriched(Enrichment::new("nodes", "badge_id", "parent_badge_id", None, EnrichmentPropertyType::List).with_keys(&[("badge_id", "parent_badge_id"), ("code", "parent_code")]), Arc::clone(&badge_node), None);
        Ok(repo)
}
