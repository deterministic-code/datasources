use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Result};
use super::super::LegacyContact;
use std::collections::HashMap;
use std::sync::Arc;

pub struct LegacyContactsRepository {
    pub(crate) inner: Arc<CRUDRepository<LegacyContact>>,
}

impl LegacyContactsRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "LegacyContact".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("LegacyContact".into(), "legacy_contacts".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("key".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("first_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("last_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("email".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
            ("imported_at".into(), SchemaColumn { type_name: "datetime".into(), nullable: true, has_default: false, is_id: false }),
        ]));
        options.ids = vec![];
        options.read_properties = vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()];
        options.create_properties = Some(vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()]);
        options.update_properties = Some(vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "LegacyContact".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("LegacyContact".into(), "OldContactsTbl".into()),
        ])));
        options.property_mappings = Some(Arc::new(DictionaryMapper::new([
            ("key".into(), "CntID".into()),
            ("first_name".into(), "FirstNm".into()),
            ("last_name".into(), "LastNm".into()),
            ("email".into(), "EmailAddr".into()),
            ("imported_at".into(), "ImpDate".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("key".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("first_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("last_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("email".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
            ("imported_at".into(), SchemaColumn { type_name: "datetime".into(), nullable: true, has_default: false, is_id: false }),
        ]));
        options.ids = vec!["key".into()];
        options.read_properties = vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()];
        options.create_properties = Some(vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()]);
        options.update_properties = Some(vec!["first_name".into(), "last_name".into(), "email".into(), "imported_at".into()]);
        options
    })
    .add_for("mysql", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "LegacyContact".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("LegacyContact".into(), "OldContactsTbl".into()),
        ])));
        options.property_mappings = Some(Arc::new(DictionaryMapper::new([
            ("key".into(), "CntID".into()),
            ("first_name".into(), "FirstNm".into()),
            ("last_name".into(), "LastNm".into()),
            ("email".into(), "EmailAddr".into()),
            ("imported_at".into(), "ImpDate".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("key".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("first_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("last_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("email".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
            ("imported_at".into(), SchemaColumn { type_name: "datetime".into(), nullable: true, has_default: false, is_id: false }),
        ]));
        options.ids = vec!["key".into()];
        options.read_properties = vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()];
        options.create_properties = Some(vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()]);
        options.update_properties = Some(vec!["first_name".into(), "last_name".into(), "email".into(), "imported_at".into()]);
        options
    })
    .add_for("postgres", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "LegacyContact".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("LegacyContact".into(), "OldContactsTbl".into()),
        ])));
        options.property_mappings = Some(Arc::new(DictionaryMapper::new([
            ("key".into(), "CntID".into()),
            ("first_name".into(), "FirstNm".into()),
            ("last_name".into(), "LastNm".into()),
            ("email".into(), "EmailAddr".into()),
            ("imported_at".into(), "ImpDate".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("key".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("first_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("last_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("email".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
            ("imported_at".into(), SchemaColumn { type_name: "datetime".into(), nullable: true, has_default: false, is_id: false }),
        ]));
        options.ids = vec!["key".into()];
        options.read_properties = vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()];
        options.create_properties = Some(vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()]);
        options.update_properties = Some(vec!["first_name".into(), "last_name".into(), "email".into(), "imported_at".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options(Arc::clone(&connection))?;
        let repo = CRUDRepository::<LegacyContact>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<LegacyContact>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "LegacyContact".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("LegacyContact".into(), "legacy_contacts".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("key".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("first_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("last_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("email".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
            ("imported_at".into(), SchemaColumn { type_name: "datetime".into(), nullable: true, has_default: false, is_id: false }),
        ]));
        options.read_properties = vec!["key".into(), "first_name".into(), "last_name".into(), "email".into(), "imported_at".into()];
        let repo = ReadonlyRepository::<LegacyContact>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for LegacyContactsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud LegacyContactsRepository, LegacyContact);
pub fn legacy_contacts_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = LegacyContactsRepository::options(Arc::clone(&connection))?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
