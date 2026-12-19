use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::ContactGroupMember;
use super::super::schemas::contact_group_member_schema;
use std::sync::Arc;

pub struct ContactGroupMembersRepository {
    pub(crate) inner: Arc<CRUDRepository<ContactGroupMember>>,
}

impl ContactGroupMembersRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactGroupMember".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactGroupMember".into(), "contact_group_members".into()),
        ])));
        options.schema = contact_group_member_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "contact_group_id".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "contact_group_id".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "contact_group_id".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactGroupMember".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactGroupMember".into(), "contact_group_members".into()),
        ])));
        options.schema = contact_group_member_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "contact_group_id".into()];
        options.create_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "contact_group_id".into()]);
        options.update_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "contact_group_id".into()]);
        options
    })
    .add_for("mysql", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactGroupMember".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactGroupMember".into(), "contact_group_members".into()),
        ])));
        options.schema = contact_group_member_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "contact_group_id".into()];
        options.create_properties = Some(vec!["contact_id".into(), "contact_group_id".into()]);
        options.update_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "contact_group_id".into()]);
        options
    })
    .add_for("postgres", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "ContactGroupMember".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactGroupMember".into(), "contact_group_members".into()),
        ])));
        options.schema = contact_group_member_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "contact_group_id".into()];
        options.create_properties = Some(vec!["contact_id".into(), "contact_group_id".into()]);
        options.update_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "contact_group_id".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<ContactGroupMember>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<ContactGroupMember>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "ContactGroupMember".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("ContactGroupMember".into(), "contact_group_members".into()),
        ])));
        options.schema = contact_group_member_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "contact_group_id".into()];
        let repo = ReadonlyRepository::<ContactGroupMember>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for ContactGroupMembersRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud ContactGroupMembersRepository, ContactGroupMember, "ContactGroupMember");
pub fn contact_group_members_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = ContactGroupMembersRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
