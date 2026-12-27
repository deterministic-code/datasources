use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::UserRole;
use super::super::schemas::user_role_schema;
use std::sync::Arc;

pub struct UserRolesRepository {
    pub(crate) inner: Arc<CRUDRepository<UserRole>>,
}

impl UserRolesRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "UserRole".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("UserRole".into(), "user_roles".into()),
        ])));
        options.schema = user_role_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "user_id".into(), "role_id".into()];
        options.create_properties = Some(vec!["user_id".into(), "role_id".into()]);
        options.update_properties = Some(vec!["uuid".into(), "user_id".into(), "role_id".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "UserRole".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("UserRole".into(), "user_roles".into()),
        ])));
        options.schema = user_role_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "user_id".into(), "role_id".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "user_id".into(), "role_id".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "user_id".into(), "role_id".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<UserRole>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<UserRole>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "UserRole".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("UserRole".into(), "user_roles".into()),
        ])));
        options.schema = user_role_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "user_id".into(), "role_id".into()];
        let repo = ReadonlyRepository::<UserRole>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for UserRolesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud UserRolesRepository, UserRole, "UserRole");
pub fn user_roles_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = UserRolesRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
