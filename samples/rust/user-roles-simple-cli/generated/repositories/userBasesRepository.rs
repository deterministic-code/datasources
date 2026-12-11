use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Result};
use super::super::UserBase;
use std::collections::HashMap;
use std::sync::Arc;

pub struct UserBasesRepository {
    pub(crate) inner: Arc<CRUDRepository<UserBase>>,
}

impl UserBasesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "UserBase".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("UserBase".into(), "users".into()),
    ])));
    options.schema = Schema::new(HashMap::from([
        ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
        ("uuid".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: true, is_id: false }),
        ("created".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: false, is_id: false }),
        ("updated".into(), SchemaColumn { type_name: "binary".into(), nullable: false, has_default: true, is_id: false }),
        ("username".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ("password".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ("is_enabled".into(), SchemaColumn { type_name: "boolean".into(), nullable: false, has_default: true, is_id: false }),
    ]));
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "username".into(), "password".into(), "is_enabled".into()];
    options.create_properties = Some(vec!["username".into(), "password".into(), "is_enabled".into()]);
    options.update_properties = Some(vec!["uuid".into(), "username".into(), "password".into(), "is_enabled".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<UserBase>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<UserBase>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "UserBase".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("UserBase".into(), "users".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("uuid".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: true, is_id: false }),
            ("created".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: false, is_id: false }),
            ("updated".into(), SchemaColumn { type_name: "binary".into(), nullable: false, has_default: true, is_id: false }),
            ("username".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("password".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("is_enabled".into(), SchemaColumn { type_name: "boolean".into(), nullable: false, has_default: true, is_id: false }),
        ]));
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "username".into(), "password".into(), "is_enabled".into()];
        let repo = ReadonlyRepository::<UserBase>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for UserBasesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud UserBasesRepository, UserBase);
pub fn user_bases_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = UserBasesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
