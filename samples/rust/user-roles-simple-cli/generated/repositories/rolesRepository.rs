use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::Role;
use super::super::schemas::role_schema;
use std::sync::Arc;

pub struct RolesRepository {
    pub(crate) inner: Arc<CRUDRepository<Role>>,
}

impl RolesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Role".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("Role".into(), "roles".into()),
    ])));
    options.schema = role_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "name".into(), "description".into(), "is_enabled".into()];
    options.create_properties = Some(vec!["name".into(), "description".into(), "is_enabled".into()]);
    options.update_properties = Some(vec!["uuid".into(), "name".into(), "description".into(), "is_enabled".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<Role>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Role>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Role".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Role".into(), "roles".into()),
        ])));
        options.schema = role_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "name".into(), "description".into(), "is_enabled".into()];
        let repo = ReadonlyRepository::<Role>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for RolesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud RolesRepository, Role, "Role");
pub fn roles_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = RolesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
