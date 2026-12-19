use datasources::{Datasource, RepositoryFactory};
use std::sync::Arc;

pub fn register(factory: &RepositoryFactory) {
    factory.register_generated::<super::groupsRepository::GroupsRepository>("Group", "groups");
    factory.register_generated::<super::rolesRepository::RolesRepository>("Role", "roles");
    factory.register_generated::<super::userBasesRepository::UserBasesRepository>("UserBase", "user_bases");
    factory.register_generated::<super::userGroupsRepository::UserGroupsRepository>("UserGroup", "user_groups");
    factory.register_generated::<super::userRolesRepository::UserRolesRepository>("UserRole", "user_roles");
}

datasources::bind_repositories!(register);

pub trait Repositories {
    fn groups(&self) -> Arc<super::groupsRepository::GroupsRepository>;
    fn roles(&self) -> Arc<super::rolesRepository::RolesRepository>;
    fn user_bases(&self) -> Arc<super::userBasesRepository::UserBasesRepository>;
    fn user_groups(&self) -> Arc<super::userGroupsRepository::UserGroupsRepository>;
    fn user_roles(&self) -> Arc<super::userRolesRepository::UserRolesRepository>;
}

impl Repositories for Arc<dyn Datasource> {
    datasources::repository_getter!(groups, groupsRepository::GroupsRepository);
    datasources::repository_getter!(roles, rolesRepository::RolesRepository);
    datasources::repository_getter!(user_bases, userBasesRepository::UserBasesRepository);
    datasources::repository_getter!(user_groups, userGroupsRepository::UserGroupsRepository);
    datasources::repository_getter!(user_roles, userRolesRepository::UserRolesRepository);
}
