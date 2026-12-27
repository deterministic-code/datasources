use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::Group;
use super::super::schemas::group_schema;
use std::sync::Arc;

pub struct GroupsRepository {
    pub(crate) inner: Arc<CRUDRepository<Group>>,
}

impl GroupsRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Group".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Group".into(), "groups".into()),
        ])));
        options.schema = group_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into(), "is_enabled".into()];
        options.create_properties = Some(vec!["name".into(), "description".into(), "is_enabled".into()]);
        options.update_properties = Some(vec!["uuid".into(), "name".into(), "description".into(), "is_enabled".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Group".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Group".into(), "groups".into()),
        ])));
        options.schema = group_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into(), "is_enabled".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "name".into(), "description".into(), "is_enabled".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "version".into(), "name".into(), "description".into(), "is_enabled".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<Group>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Group>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Group".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Group".into(), "groups".into()),
        ])));
        options.schema = group_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "name".into(), "description".into(), "is_enabled".into()];
        let repo = ReadonlyRepository::<Group>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for GroupsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud GroupsRepository, Group, "Group");
pub fn groups_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = GroupsRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
