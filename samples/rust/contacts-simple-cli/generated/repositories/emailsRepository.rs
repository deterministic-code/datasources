use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, Enrichment, EnrichmentPropertyType, Association, GraphReadonlyEnrichmentStrategy, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::Email;
use super::super::schemas::email_schema;
use super::emailAttributesRepository::EmailAttributesRepository;
use super::labelsRepository::LabelsRepository;
use super::emailLabelsRepository::EmailLabelsRepository;
use super::emailTypesRepository::EmailTypesRepository;
use std::sync::Arc;

pub struct EmailsRepository {
    pub(crate) inner: Arc<CRUDRepository<Email>>,
    pub email_attribute: EmailAttributesRepository,
    pub label: LabelsRepository,
    pub email_label: EmailLabelsRepository,
    pub email_type: EmailTypesRepository,
}

impl EmailsRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Email".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("Email".into(), "emails".into()),
    ])));
    options.schema = email_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "address".into(), "display_name".into(), "is_primary".into(), "email_type_id".into()];
    options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "address".into(), "display_name".into(), "is_primary".into()]);
    options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "address".into(), "display_name".into(), "is_primary".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let email_attribute = EmailAttributesRepository::new(Arc::clone(&connection))?;
        let label = LabelsRepository::new(Arc::clone(&connection))?;
        let email_label = EmailLabelsRepository::new(Arc::clone(&connection))?;
        let email_type = EmailTypesRepository::new(Arc::clone(&connection))?;
        let options = Self::options()?;
        let mut repo = CRUDRepository::<Email>::new(Arc::clone(&connection), options)?;
        repo.add_enriched(Enrichment::new("attributes", "id", "email_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("key"), &email_attribute, None);
        repo.add_linked(Enrichment::new("labels", "id", "id", Some("name".into()), EnrichmentPropertyType::List).linked(Association::new("email_id", "label_id")), &label, Arc::clone(&email_label.inner) as Arc<dyn ICRUDRepository<_>>, None);
        repo.add_enriched(Enrichment::new("email_type_name", "email_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), &email_type, None);
        repo.add_enriched(Enrichment::new("description", "email_type_id", "id", Some("description".into()), EnrichmentPropertyType::Object), &email_type, None);
        Ok(Self { inner: Arc::new(repo), email_attribute, label, email_label, email_type })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Email>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Email".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Email".into(), "emails".into()),
        ])));
        options.schema = email_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "address".into(), "display_name".into(), "is_primary".into(), "email_type_id".into()];
        let email_attribute = EmailAttributesRepository::new(Arc::clone(&connection))?;
        let label = LabelsRepository::new(Arc::clone(&connection))?;
        let email_label = EmailLabelsRepository::new(Arc::clone(&connection))?;
        let email_type = EmailTypesRepository::new(Arc::clone(&connection))?;
        let mut repo = ReadonlyRepository::<Email>::new(connection, options.clone())?;
        repo.add_enriched(Enrichment::new("attributes", "id", "email_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("key"), &email_attribute, None);
        repo.add_enriched(Enrichment::new("labels", "id", "id", Some("name".into()), EnrichmentPropertyType::List).linked(Association::new("email_id", "label_id")), &label, Some(Arc::new(GraphReadonlyEnrichmentStrategy::new(&email_label))));
        repo.add_enriched(Enrichment::new("email_type_name", "email_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), &email_type, None);
        repo.add_enriched(Enrichment::new("description", "email_type_id", "id", Some("description".into()), EnrichmentPropertyType::Object), &email_type, None);
        Ok(repo)
    }
}

impl Clone for EmailsRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            email_attribute: self.email_attribute.clone(),
            label: self.label.clone(),
            email_label: self.email_label.clone(),
            email_type: self.email_type.clone(),
        }
    }
}

datasources::forward_repository!(crud EmailsRepository, Email, "Email");
pub fn emails_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let email_attribute = Arc::new(super::emailAttributesRepository::email_attributes_row_repository(Arc::clone(&connection))?);
        let label = Arc::new(super::labelsRepository::labels_row_repository(Arc::clone(&connection))?);
        let email_label = Arc::new(super::emailLabelsRepository::email_labels_row_repository(Arc::clone(&connection))?);
        let email_type = Arc::new(super::emailTypesRepository::email_types_row_repository(Arc::clone(&connection))?);
        let options = EmailsRepository::options()?;
        let mut repo = CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), options)?;
        repo.add_enriched(Enrichment::new("attributes", "id", "email_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("key"), Arc::clone(&email_attribute), None);
        repo.add_linked(Enrichment::new("labels", "id", "id", Some("name".into()), EnrichmentPropertyType::List).linked(Association::new("email_id", "label_id")), Arc::clone(&label), Arc::clone(&email_label) as Arc<dyn ICRUDRepository<_>>, None);
        repo.add_enriched(Enrichment::new("email_type_name", "email_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), Arc::clone(&email_type), None);
        repo.add_enriched(Enrichment::new("description", "email_type_id", "id", Some("description".into()), EnrichmentPropertyType::Object), Arc::clone(&email_type), None);
        Ok(repo)
}
