use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::WardAlias;
use super::super::schemas::ward_alias_schema;
use std::sync::Arc;

pub struct WardAliasesRepository {
    pub(crate) inner: Arc<CRUDRepository<WardAlias>>,
}

impl WardAliasesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "WardAlias".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("WardAlias".into(), "ward_aliases".into()),
    ])));
    options.schema = ward_alias_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "parent_region_id".into(), "parent_ward_id".into(), "name".into()];
    options.create_properties = Some(vec!["parent_region_id".into(), "parent_ward_id".into(), "name".into()]);
    options.update_properties = Some(vec!["parent_region_id".into(), "parent_ward_id".into(), "name".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<WardAlias>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<WardAlias>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "WardAlias".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("WardAlias".into(), "ward_aliases".into()),
        ])));
        options.schema = ward_alias_schema();
        options.read_properties = vec!["id".into(), "parent_region_id".into(), "parent_ward_id".into(), "name".into()];
        let repo = ReadonlyRepository::<WardAlias>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for WardAliasesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud WardAliasesRepository, WardAlias, "WardAlias");
pub fn ward_aliases_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = WardAliasesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
