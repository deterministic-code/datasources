use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, Enrichment, EnrichmentPropertyType, Association, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Schema, SchemaColumn, Result};
use super::super::Phone;
use super::phoneAttributesRepository::PhoneAttributesRepository;
use super::labelsRepository::LabelsRepository;
use super::phoneLabelsRepository::PhoneLabelsRepository;
use super::phoneTypesRepository::PhoneTypesRepository;
use std::collections::HashMap;
use std::sync::Arc;

pub struct PhonesRepository {
    pub(crate) inner: Arc<CRUDRepository<Phone>>,
    pub phone_attribute: PhoneAttributesRepository,
    pub label: LabelsRepository,
    pub phone_label: PhoneLabelsRepository,
    pub phone_type: PhoneTypesRepository,
}

impl PhonesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Phone".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("Phone".into(), "phones".into()),
    ])));
    options.schema = Schema::new(HashMap::from([
        ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
        ("uuid".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: true, is_id: false }),
        ("created".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
        ("updated".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
        ("version".into(), SchemaColumn { type_name: "binary".into(), nullable: false, has_default: true, is_id: false }),
        ("contact_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: false }),
        ("number".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ("display_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ("extention".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ("is_primary".into(), SchemaColumn { type_name: "boolean".into(), nullable: false, has_default: false, is_id: false }),
        ("is_verified".into(), SchemaColumn { type_name: "boolean".into(), nullable: false, has_default: true, is_id: false }),
        ("phone_type_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ("description".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: true, is_id: false }),
    ]));
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "number".into(), "display_name".into(), "extention".into(), "is_primary".into(), "is_verified".into(), "phone_type_id".into()];
    options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "number".into(), "display_name".into(), "extention".into(), "is_primary".into(), "is_verified".into()]);
    options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "number".into(), "display_name".into(), "extention".into(), "is_primary".into(), "is_verified".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let phone_attribute = PhoneAttributesRepository::new(Arc::clone(&connection))?;
        let label = LabelsRepository::new(Arc::clone(&connection))?;
        let phone_label = PhoneLabelsRepository::new(Arc::clone(&connection))?;
        let phone_type = PhoneTypesRepository::new(Arc::clone(&connection))?;
        let options = Self::options()?;
        let mut repo = CRUDRepository::<Phone>::new(Arc::clone(&connection), options)?;
        repo.add_enriched(Enrichment::new("attributes", "id", "phone_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("key"), &phone_attribute, None);
        repo.add_linked(Enrichment::new("labels", "id", "id", Some("name".into()), EnrichmentPropertyType::List).linked(Association::new("phone_id", "label_id")), &label, Arc::clone(&phone_label.inner) as Arc<dyn ICRUDRepository<_>>, None);
        repo.add_enriched(Enrichment::new("phone_type_name", "phone_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), &phone_type, None);
        repo.add_enriched(Enrichment::new("description", "phone_type_id", "id", Some("description".into()), EnrichmentPropertyType::Object), &phone_type, None);
        Ok(Self { inner: Arc::new(repo), phone_attribute, label, phone_label, phone_type })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Phone>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Phone".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Phone".into(), "phones".into()),
        ])));
        options.schema = Schema::new(HashMap::from([
            ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
            ("uuid".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: true, is_id: false }),
            ("created".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
            ("updated".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
            ("version".into(), SchemaColumn { type_name: "binary".into(), nullable: false, has_default: true, is_id: false }),
            ("contact_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: false }),
            ("number".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("display_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("extention".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("is_primary".into(), SchemaColumn { type_name: "boolean".into(), nullable: false, has_default: false, is_id: false }),
            ("is_verified".into(), SchemaColumn { type_name: "boolean".into(), nullable: false, has_default: true, is_id: false }),
            ("phone_type_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
            ("description".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: true, is_id: false }),
        ]));
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "number".into(), "display_name".into(), "extention".into(), "is_primary".into(), "is_verified".into(), "phone_type_id".into()];
        let phone_attribute = PhoneAttributesRepository::new(Arc::clone(&connection))?;
        let label = LabelsRepository::new(Arc::clone(&connection))?;
        let phone_type = PhoneTypesRepository::new(Arc::clone(&connection))?;
        let mut repo = ReadonlyRepository::<Phone>::new(connection, options.clone())?;
        repo.add_enriched(Enrichment::new("attributes", "id", "phone_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("key"), &phone_attribute, None);
        repo.add_enriched(Enrichment::new("labels", "id", "id", Some("name".into()), EnrichmentPropertyType::List), &label, None);
        repo.add_enriched(Enrichment::new("phone_type_name", "phone_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), &phone_type, None);
        repo.add_enriched(Enrichment::new("description", "phone_type_id", "id", Some("description".into()), EnrichmentPropertyType::Object), &phone_type, None);
        Ok(repo)
    }
}

impl Clone for PhonesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            phone_attribute: self.phone_attribute.clone(),
            label: self.label.clone(),
            phone_label: self.phone_label.clone(),
            phone_type: self.phone_type.clone(),
        }
    }
}

datasources::forward_repository!(crud PhonesRepository, Phone);
pub fn phones_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let phone_attribute = Arc::new(super::phoneAttributesRepository::phone_attributes_row_repository(Arc::clone(&connection))?);
        let label = Arc::new(super::labelsRepository::labels_row_repository(Arc::clone(&connection))?);
        let phone_label = Arc::new(super::phoneLabelsRepository::phone_labels_row_repository(Arc::clone(&connection))?);
        let phone_type = Arc::new(super::phoneTypesRepository::phone_types_row_repository(Arc::clone(&connection))?);
        let options = PhonesRepository::options()?;
        let mut repo = CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), options)?;
        repo.add_enriched(Enrichment::new("attributes", "id", "phone_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("key"), Arc::clone(&phone_attribute), None);
        repo.add_linked(Enrichment::new("labels", "id", "id", Some("name".into()), EnrichmentPropertyType::List).linked(Association::new("phone_id", "label_id")), Arc::clone(&label), Arc::clone(&phone_label) as Arc<dyn ICRUDRepository<_>>, None);
        repo.add_enriched(Enrichment::new("phone_type_name", "phone_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), Arc::clone(&phone_type), None);
        repo.add_enriched(Enrichment::new("description", "phone_type_id", "id", Some("description".into()), EnrichmentPropertyType::Object), Arc::clone(&phone_type), None);
        Ok(repo)
}
