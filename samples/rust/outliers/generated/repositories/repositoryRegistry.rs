use datasources::{Datasource, RepositoryFactory};
use std::sync::Arc;

pub fn register(factory: &RepositoryFactory) {
    factory.register_generated::<super::badgeAliasesRepository::BadgeAliasesRepository>("BadgeAlias", "badge_aliases");
    factory.register_generated::<super::badgeNodesRepository::BadgeNodesRepository>("BadgeNode", "badge_nodes");
    factory.register_generated::<super::badgeSettingsRepository::BadgeSettingsRepository>("BadgeSetting", "badge_settings");
    factory.register_generated::<super::badgeViewsRepository::BadgeViewsRepository>("BadgeView", "badge_views");
    factory.register_generated::<super::categoriesRepository::CategoriesRepository>("Category", "categories");
    factory.register_generated::<super::categoryTreesRepository::CategoryTreesRepository>("CategoryTree", "category_trees");
    factory.register_generated::<super::nodesRepository::NodesRepository>("Node", "nodes");
    factory.register_generated::<super::nodeEdgesRepository::NodeEdgesRepository>("NodeEdge", "node_edges");
    factory.register_generated::<super::nodeGraphsRepository::NodeGraphsRepository>("NodeGraph", "node_graphs");
    factory.register_generated::<super::regionCategoriesRepository::RegionCategoriesRepository>("RegionCategory", "region_categories");
    factory.register_generated::<super::regionCategoryTreesRepository::RegionCategoryTreesRepository>("RegionCategoryTree", "region_category_trees");
    factory.register_generated::<super::wardAliasesRepository::WardAliasesRepository>("WardAlias", "ward_aliases");
    factory.register_generated::<super::wardNodesRepository::WardNodesRepository>("WardNode", "ward_nodes");
    factory.register_generated::<super::wardSettingsRepository::WardSettingsRepository>("WardSetting", "ward_settings");
    factory.register_generated::<super::wardViewsRepository::WardViewsRepository>("WardView", "ward_views");
}

datasources::bind_repositories!(register);

pub trait Repositories {
    fn badge_aliases(&self) -> Arc<super::badgeAliasesRepository::BadgeAliasesRepository>;
    fn badge_nodes(&self) -> Arc<super::badgeNodesRepository::BadgeNodesRepository>;
    fn badge_settings(&self) -> Arc<super::badgeSettingsRepository::BadgeSettingsRepository>;
    fn badge_views(&self) -> Arc<super::badgeViewsRepository::BadgeViewsRepository>;
    fn categories(&self) -> Arc<super::categoriesRepository::CategoriesRepository>;
    fn category_trees(&self) -> Arc<super::categoryTreesRepository::CategoryTreesRepository>;
    fn nodes(&self) -> Arc<super::nodesRepository::NodesRepository>;
    fn node_edges(&self) -> Arc<super::nodeEdgesRepository::NodeEdgesRepository>;
    fn node_graphs(&self) -> Arc<super::nodeGraphsRepository::NodeGraphsRepository>;
    fn region_categories(&self) -> Arc<super::regionCategoriesRepository::RegionCategoriesRepository>;
    fn region_category_trees(&self) -> Arc<super::regionCategoryTreesRepository::RegionCategoryTreesRepository>;
    fn ward_aliases(&self) -> Arc<super::wardAliasesRepository::WardAliasesRepository>;
    fn ward_nodes(&self) -> Arc<super::wardNodesRepository::WardNodesRepository>;
    fn ward_settings(&self) -> Arc<super::wardSettingsRepository::WardSettingsRepository>;
    fn ward_views(&self) -> Arc<super::wardViewsRepository::WardViewsRepository>;
}

impl Repositories for Arc<dyn Datasource> {
    datasources::repository_getter!(badge_aliases, badgeAliasesRepository::BadgeAliasesRepository);
    datasources::repository_getter!(badge_nodes, badgeNodesRepository::BadgeNodesRepository);
    datasources::repository_getter!(badge_settings, badgeSettingsRepository::BadgeSettingsRepository);
    datasources::repository_getter!(badge_views, badgeViewsRepository::BadgeViewsRepository);
    datasources::repository_getter!(categories, categoriesRepository::CategoriesRepository);
    datasources::repository_getter!(category_trees, categoryTreesRepository::CategoryTreesRepository);
    datasources::repository_getter!(nodes, nodesRepository::NodesRepository);
    datasources::repository_getter!(node_edges, nodeEdgesRepository::NodeEdgesRepository);
    datasources::repository_getter!(node_graphs, nodeGraphsRepository::NodeGraphsRepository);
    datasources::repository_getter!(region_categories, regionCategoriesRepository::RegionCategoriesRepository);
    datasources::repository_getter!(region_category_trees, regionCategoryTreesRepository::RegionCategoryTreesRepository);
    datasources::repository_getter!(ward_aliases, wardAliasesRepository::WardAliasesRepository);
    datasources::repository_getter!(ward_nodes, wardNodesRepository::WardNodesRepository);
    datasources::repository_getter!(ward_settings, wardSettingsRepository::WardSettingsRepository);
    datasources::repository_getter!(ward_views, wardViewsRepository::WardViewsRepository);
}
