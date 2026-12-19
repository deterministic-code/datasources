use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::UserGroup;
use super::super::schemas::user_group_schema;
use std::sync::Arc;

pub struct UserGroupsRepository {
    pub(crate) inner: Arc<CRUDRepository<UserGroup>>,
}

impl UserGroupsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "UserGroup".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("UserGroup".into(), "user_groups".into()),
    ])));
    options.schema = user_group_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "user_id".into(), "group_id".into()];
    options.create_properties = Some(vec!["user_id".into(), "group_id".into()]);
    options.update_properties = Some(vec!["uuid".into(), "user_id".into(), "group_id".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<UserGroup>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<UserGroup>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "UserGroup".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("UserGroup".into(), "user_groups".into()),
        ])));
        options.schema = user_group_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "user_id".into(), "group_id".into()];
        let repo = ReadonlyRepository::<UserGroup>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for UserGroupsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud UserGroupsRepository, UserGroup, "UserGroup");
pub fn user_groups_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = UserGroupsRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
