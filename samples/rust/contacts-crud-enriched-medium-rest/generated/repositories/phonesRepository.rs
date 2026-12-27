use datasources::{Connection, CRUDRepository, CRUDRepositoryBuilder, CRUDRepositoryOptions, DictionaryMapper, Enrichment, EnrichmentPropertyType, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::Phone;
use super::super::schemas::phone_schema;
use super::phoneTypesRepository::PhoneTypesRepository;
use std::sync::Arc;

pub struct PhonesRepository {
    pub(crate) inner: Arc<CRUDRepository<Phone>>,
    pub phone_type: PhoneTypesRepository,
}

impl PhonesRepository {
    pub fn options(connection: Arc<dyn Connection>) -> Result<CRUDRepositoryOptions> {
    let options = CRUDRepositoryBuilder::new()
    .add({
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Phone".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Phone".into(), "phone_bases".into()),
        ])));
        options.schema = phone_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "number".into(), "label".into(), "phone_type_id".into()];
        options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "number".into(), "label".into()]);
        options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "number".into(), "label".into()]);
        options
    })
    .add_for("sqlite", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Phone".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Phone".into(), "phones".into()),
        ])));
        options.schema = phone_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "number".into(), "label".into(), "phone_type_id".into()];
        options.create_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "number".into(), "label".into()]);
        options.update_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "number".into(), "label".into()]);
        options
    })
    .add_for("mysql", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Phone".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Phone".into(), "phones".into()),
        ])));
        options.schema = phone_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "number".into(), "label".into(), "phone_type_id".into()];
        options.create_properties = Some(vec!["contact_id".into(), "number".into(), "label".into()]);
        options.update_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "number".into(), "label".into()]);
        options
    })
    .add_for("postgres", {
        let mut options = CRUDRepositoryOptions::default();
        options.entity = "Phone".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Phone".into(), "phones".into()),
        ])));
        options.schema = phone_schema();
        options.ids = vec!["id".into()];
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "number".into(), "label".into(), "phone_type_id".into()];
        options.create_properties = Some(vec!["contact_id".into(), "number".into(), "label".into()]);
        options.update_properties = Some(vec!["uuid".into(), "version".into(), "contact_id".into(), "number".into(), "label".into()]);
        options
    })
    .for_connection(connection.as_ref())?;

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let phone_type = PhoneTypesRepository::new(Arc::clone(&connection))?;
        let options = Self::options(Arc::clone(&connection))?;
        let mut repo = CRUDRepository::<Phone>::new(Arc::clone(&connection), options)?;
        repo.add_enriched(Enrichment::new("phone_type_name", "phone_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), &phone_type, None);
        repo.add_enriched(Enrichment::new("description", "phone_type_id", "id", Some("description".into()), EnrichmentPropertyType::Object), &phone_type, None);
        Ok(Self { inner: Arc::new(repo), phone_type })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Phone>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Phone".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Phone".into(), "phone_bases".into()),
        ])));
        options.schema = phone_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "number".into(), "label".into(), "phone_type_id".into()];
        let phone_type = PhoneTypesRepository::new(Arc::clone(&connection))?;
        let mut repo = ReadonlyRepository::<Phone>::new(connection, options.clone())?;
        repo.add_enriched(Enrichment::new("phone_type_name", "phone_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), &phone_type, None);
        repo.add_enriched(Enrichment::new("description", "phone_type_id", "id", Some("description".into()), EnrichmentPropertyType::Object), &phone_type, None);
        Ok(repo)
    }
}

impl Clone for PhonesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            phone_type: self.phone_type.clone(),
        }
    }
}

datasources::forward_repository!(crud PhonesRepository, Phone, "Phone");
pub fn phones_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let phone_type = Arc::new(super::phoneTypesRepository::phone_types_row_repository(Arc::clone(&connection))?);
        let options = PhonesRepository::options(Arc::clone(&connection))?;
        let mut repo = CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), options)?;
        repo.add_enriched(Enrichment::new("phone_type_name", "phone_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), Arc::clone(&phone_type), None);
        repo.add_enriched(Enrichment::new("description", "phone_type_id", "id", Some("description".into()), EnrichmentPropertyType::Object), Arc::clone(&phone_type), None);
        Ok(repo)
}
