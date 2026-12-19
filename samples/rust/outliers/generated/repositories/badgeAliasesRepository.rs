use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::BadgeAlias;
use super::super::schemas::badge_alias_schema;
use std::sync::Arc;

pub struct BadgeAliasesRepository {
    pub(crate) inner: Arc<CRUDRepository<BadgeAlias>>,
}

impl BadgeAliasesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "BadgeAlias".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("BadgeAlias".into(), "badge_aliases".into()),
    ])));
    options.schema = badge_alias_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "parent_badge_id".into(), "parent_code".into(), "name".into()];
    options.create_properties = Some(vec!["parent_badge_id".into(), "parent_code".into(), "name".into()]);
    options.update_properties = Some(vec!["parent_badge_id".into(), "parent_code".into(), "name".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let options = Self::options()?;
        let repo = CRUDRepository::<BadgeAlias>::new(connection, options)?;
        Ok(Self { inner: Arc::new(repo) })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<BadgeAlias>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "BadgeAlias".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("BadgeAlias".into(), "badge_aliases".into()),
        ])));
        options.schema = badge_alias_schema();
        options.read_properties = vec!["id".into(), "parent_badge_id".into(), "parent_code".into(), "name".into()];
        let repo = ReadonlyRepository::<BadgeAlias>::new(connection, options.clone())?;
        Ok(repo)
    }
}

impl Clone for BadgeAliasesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

datasources::forward_repository!(crud BadgeAliasesRepository, BadgeAlias, "BadgeAlias");
pub fn badge_aliases_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let options = BadgeAliasesRepository::options()?;
    CRUDRepository::<datasources::Row>::new(connection, options)
}
