use datasources::{Datasource, RepositoryFactory};
use std::sync::Arc;

pub fn register(factory: &RepositoryFactory) {
    factory.register_generated::<super::addressesRepository::AddressesRepository>("Address", "addresses");
    factory.register_generated::<super::addressTypesRepository::AddressTypesRepository>("AddressType", "address_types");
    factory.register_generated::<super::categoriesRepository::CategoriesRepository>("Category", "categories");
    factory.register_generated::<super::contactsRepository::ContactsRepository>("Contact", "contacts");
    factory.register_generated::<super::contactChangeLogsRepository::ContactChangeLogsRepository>("ContactChangeLog", "contact_change_logs");
    factory.register_generated::<super::contactGroupsRepository::ContactGroupsRepository>("ContactGroup", "contact_groups");
    factory.register_generated::<super::contactGroupMembersRepository::ContactGroupMembersRepository>("ContactGroupMember", "contact_group_members");
    factory.register_generated::<super::contactPreferencesRepository::ContactPreferencesRepository>("ContactPreference", "contact_preferences");
    factory.register_generated::<super::contactSettingsRepository::ContactSettingsRepository>("ContactSetting", "contact_settings");
    factory.register_generated::<super::contactSourcesRepository::ContactSourcesRepository>("ContactSource", "contact_sources");
    factory.register_generated::<super::gameSettingsRepository::GameSettingsRepository>("GameSetting", "game_settings");
    factory.register_generated::<super::gameStatesRepository::GameStatesRepository>("GameState", "game_states");
    factory.register_generated::<super::gamesRepository::GamesRepository>("Game", "games");
    factory.register_generated::<super::gamesCategoriesRepository::GamesCategoriesRepository>("GamesCategory", "games_categories");
    factory.register_generated::<super::groupsRepository::GroupsRepository>("Group", "groups");
    factory.register_generated::<super::itemGraphsRepository::ItemGraphsRepository>("ItemGraph", "item_graphs");
    factory.register_generated::<super::itemLinksRepository::ItemLinksRepository>("ItemLink", "item_links");
    factory.register_generated::<super::itemsRepository::ItemsRepository>("Item", "items");
    factory.register_generated::<super::legacyContactsRepository::LegacyContactsRepository>("LegacyContact", "legacy_contacts");
    factory.register_generated::<super::phonesRepository::PhonesRepository>("Phone", "phones");
    factory.register_generated::<super::phoneTypesRepository::PhoneTypesRepository>("PhoneType", "phone_types");
    factory.register_generated::<super::reviewsRepository::ReviewsRepository>("Review", "reviews");
    factory.register_generated::<super::rolesRepository::RolesRepository>("Role", "roles");
    factory.register_generated::<super::skillTreesRepository::SkillTreesRepository>("SkillTree", "skill_trees");
    factory.register_generated::<super::skillsRepository::SkillsRepository>("Skill", "skills");
    factory.register_generated::<super::usersRepository::UsersRepository>("User", "users");
    factory.register_generated::<super::userGroupsRepository::UserGroupsRepository>("UserGroup", "user_groups");
    factory.register_generated::<super::userRolesRepository::UserRolesRepository>("UserRole", "user_roles");
    factory.register_generated::<super::userSettingsRepository::UserSettingsRepository>("UserSetting", "user_settings");
}

datasources::bind_repositories!(register);

pub trait Repositories {
    fn addresses(&self) -> Arc<super::addressesRepository::AddressesRepository>;
    fn address_types(&self) -> Arc<super::addressTypesRepository::AddressTypesRepository>;
    fn categories(&self) -> Arc<super::categoriesRepository::CategoriesRepository>;
    fn contacts(&self) -> Arc<super::contactsRepository::ContactsRepository>;
    fn contact_change_logs(&self) -> Arc<super::contactChangeLogsRepository::ContactChangeLogsRepository>;
    fn contact_groups(&self) -> Arc<super::contactGroupsRepository::ContactGroupsRepository>;
    fn contact_group_members(&self) -> Arc<super::contactGroupMembersRepository::ContactGroupMembersRepository>;
    fn contact_preferences(&self) -> Arc<super::contactPreferencesRepository::ContactPreferencesRepository>;
    fn contact_settings(&self) -> Arc<super::contactSettingsRepository::ContactSettingsRepository>;
    fn contact_sources(&self) -> Arc<super::contactSourcesRepository::ContactSourcesRepository>;
    fn game_settings(&self) -> Arc<super::gameSettingsRepository::GameSettingsRepository>;
    fn game_states(&self) -> Arc<super::gameStatesRepository::GameStatesRepository>;
    fn games(&self) -> Arc<super::gamesRepository::GamesRepository>;
    fn games_categories(&self) -> Arc<super::gamesCategoriesRepository::GamesCategoriesRepository>;
    fn groups(&self) -> Arc<super::groupsRepository::GroupsRepository>;
    fn item_graphs(&self) -> Arc<super::itemGraphsRepository::ItemGraphsRepository>;
    fn item_links(&self) -> Arc<super::itemLinksRepository::ItemLinksRepository>;
    fn items(&self) -> Arc<super::itemsRepository::ItemsRepository>;
    fn legacy_contacts(&self) -> Arc<super::legacyContactsRepository::LegacyContactsRepository>;
    fn phones(&self) -> Arc<super::phonesRepository::PhonesRepository>;
    fn phone_types(&self) -> Arc<super::phoneTypesRepository::PhoneTypesRepository>;
    fn reviews(&self) -> Arc<super::reviewsRepository::ReviewsRepository>;
    fn roles(&self) -> Arc<super::rolesRepository::RolesRepository>;
    fn skill_trees(&self) -> Arc<super::skillTreesRepository::SkillTreesRepository>;
    fn skills(&self) -> Arc<super::skillsRepository::SkillsRepository>;
    fn users(&self) -> Arc<super::usersRepository::UsersRepository>;
    fn user_groups(&self) -> Arc<super::userGroupsRepository::UserGroupsRepository>;
    fn user_roles(&self) -> Arc<super::userRolesRepository::UserRolesRepository>;
    fn user_settings(&self) -> Arc<super::userSettingsRepository::UserSettingsRepository>;
}

impl Repositories for Arc<dyn Datasource> {
    datasources::repository_getter!(addresses, addressesRepository::AddressesRepository);
    datasources::repository_getter!(address_types, addressTypesRepository::AddressTypesRepository);
    datasources::repository_getter!(categories, categoriesRepository::CategoriesRepository);
    datasources::repository_getter!(contacts, contactsRepository::ContactsRepository);
    datasources::repository_getter!(contact_change_logs, contactChangeLogsRepository::ContactChangeLogsRepository);
    datasources::repository_getter!(contact_groups, contactGroupsRepository::ContactGroupsRepository);
    datasources::repository_getter!(contact_group_members, contactGroupMembersRepository::ContactGroupMembersRepository);
    datasources::repository_getter!(contact_preferences, contactPreferencesRepository::ContactPreferencesRepository);
    datasources::repository_getter!(contact_settings, contactSettingsRepository::ContactSettingsRepository);
    datasources::repository_getter!(contact_sources, contactSourcesRepository::ContactSourcesRepository);
    datasources::repository_getter!(game_settings, gameSettingsRepository::GameSettingsRepository);
    datasources::repository_getter!(game_states, gameStatesRepository::GameStatesRepository);
    datasources::repository_getter!(games, gamesRepository::GamesRepository);
    datasources::repository_getter!(games_categories, gamesCategoriesRepository::GamesCategoriesRepository);
    datasources::repository_getter!(groups, groupsRepository::GroupsRepository);
    datasources::repository_getter!(item_graphs, itemGraphsRepository::ItemGraphsRepository);
    datasources::repository_getter!(item_links, itemLinksRepository::ItemLinksRepository);
    datasources::repository_getter!(items, itemsRepository::ItemsRepository);
    datasources::repository_getter!(legacy_contacts, legacyContactsRepository::LegacyContactsRepository);
    datasources::repository_getter!(phones, phonesRepository::PhonesRepository);
    datasources::repository_getter!(phone_types, phoneTypesRepository::PhoneTypesRepository);
    datasources::repository_getter!(reviews, reviewsRepository::ReviewsRepository);
    datasources::repository_getter!(roles, rolesRepository::RolesRepository);
    datasources::repository_getter!(skill_trees, skillTreesRepository::SkillTreesRepository);
    datasources::repository_getter!(skills, skillsRepository::SkillsRepository);
    datasources::repository_getter!(users, usersRepository::UsersRepository);
    datasources::repository_getter!(user_groups, userGroupsRepository::UserGroupsRepository);
    datasources::repository_getter!(user_roles, userRolesRepository::UserRolesRepository);
    datasources::repository_getter!(user_settings, userSettingsRepository::UserSettingsRepository);
}
