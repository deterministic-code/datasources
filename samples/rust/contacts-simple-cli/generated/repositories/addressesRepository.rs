use datasources::{Connection, CRUDRepository, CRUDRepositoryOptions, DictionaryMapper, Enrichment, EnrichmentPropertyType, Association, GraphReadonlyEnrichmentStrategy, ICRUDRepository, ReadonlyRepository, ReadonlyRepositoryMappingOptions, Result};
use super::super::Address;
use super::super::schemas::address_schema;
use super::addressAttributesRepository::AddressAttributesRepository;
use super::labelsRepository::LabelsRepository;
use super::addressLabelsRepository::AddressLabelsRepository;
use super::addressTypesRepository::AddressTypesRepository;
use std::sync::Arc;

pub struct AddressesRepository {
    pub(crate) inner: Arc<CRUDRepository<Address>>,
    pub address_attribute: AddressAttributesRepository,
    pub label: LabelsRepository,
    pub address_label: AddressLabelsRepository,
    pub address_type: AddressTypesRepository,
}

impl AddressesRepository {
    pub fn options() -> Result<CRUDRepositoryOptions> {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "Address".into();
    options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
        ("Address".into(), "addresses".into()),
    ])));
    options.schema = address_schema();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "display_name".into(), "line_1".into(), "line_2".into(), "line_3".into(), "neighborhood".into(), "district".into(), "city".into(), "state_province".into(), "postal_code".into(), "country_code".into(), "formatted_address".into(), "latitude".into(), "longitude".into(), "is_primary".into(), "address_type_id".into()];
    options.create_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "display_name".into(), "line_1".into(), "line_2".into(), "line_3".into(), "neighborhood".into(), "district".into(), "city".into(), "state_province".into(), "postal_code".into(), "country_code".into(), "formatted_address".into(), "latitude".into(), "longitude".into(), "is_primary".into()]);
    options.update_properties = Some(vec!["uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "display_name".into(), "line_1".into(), "line_2".into(), "line_3".into(), "neighborhood".into(), "district".into(), "city".into(), "state_province".into(), "postal_code".into(), "country_code".into(), "formatted_address".into(), "latitude".into(), "longitude".into(), "is_primary".into()]);

        Ok(options)
    }

    pub fn new(connection: Arc<dyn Connection>) -> Result<Self> {
        let address_attribute = AddressAttributesRepository::new(Arc::clone(&connection))?;
        let label = LabelsRepository::new(Arc::clone(&connection))?;
        let address_label = AddressLabelsRepository::new(Arc::clone(&connection))?;
        let address_type = AddressTypesRepository::new(Arc::clone(&connection))?;
        let options = Self::options()?;
        let mut repo = CRUDRepository::<Address>::new(Arc::clone(&connection), options)?;
        repo.add_enriched(Enrichment::new("attributes", "id", "address_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("key"), &address_attribute, None);
        repo.add_linked(Enrichment::new("labels", "id", "id", Some("name".into()), EnrichmentPropertyType::List).linked(Association::new("address_id", "label_id")), &label, Arc::clone(&address_label.inner) as Arc<dyn ICRUDRepository<_>>, None);
        repo.add_enriched(Enrichment::new("address_type_name", "address_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), &address_type, None);
        repo.add_enriched(Enrichment::new("description", "address_type_id", "id", Some("description".into()), EnrichmentPropertyType::Object), &address_type, None);
        Ok(Self { inner: Arc::new(repo), address_attribute, label, address_label, address_type })
    }

    pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<Address>> {
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.entity = "Address".into();
        options.entity_mapper = Some(Arc::new(DictionaryMapper::new([
            ("Address".into(), "addresses".into()),
        ])));
        options.schema = address_schema();
        options.read_properties = vec!["id".into(), "uuid".into(), "created".into(), "updated".into(), "version".into(), "contact_id".into(), "display_name".into(), "line_1".into(), "line_2".into(), "line_3".into(), "neighborhood".into(), "district".into(), "city".into(), "state_province".into(), "postal_code".into(), "country_code".into(), "formatted_address".into(), "latitude".into(), "longitude".into(), "is_primary".into(), "address_type_id".into()];
        let address_attribute = AddressAttributesRepository::new(Arc::clone(&connection))?;
        let label = LabelsRepository::new(Arc::clone(&connection))?;
        let address_label = AddressLabelsRepository::new(Arc::clone(&connection))?;
        let address_type = AddressTypesRepository::new(Arc::clone(&connection))?;
        let mut repo = ReadonlyRepository::<Address>::new(connection, options.clone())?;
        repo.add_enriched(Enrichment::new("attributes", "id", "address_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("key"), &address_attribute, None);
        repo.add_enriched(Enrichment::new("labels", "id", "id", Some("name".into()), EnrichmentPropertyType::List).linked(Association::new("address_id", "label_id")), &label, Some(Arc::new(GraphReadonlyEnrichmentStrategy::new(&address_label))));
        repo.add_enriched(Enrichment::new("address_type_name", "address_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), &address_type, None);
        repo.add_enriched(Enrichment::new("description", "address_type_id", "id", Some("description".into()), EnrichmentPropertyType::Object), &address_type, None);
        Ok(repo)
    }
}

impl Clone for AddressesRepository {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            address_attribute: self.address_attribute.clone(),
            label: self.label.clone(),
            address_label: self.address_label.clone(),
            address_type: self.address_type.clone(),
        }
    }
}

datasources::forward_repository!(crud AddressesRepository, Address, "Address");
pub fn addresses_row_repository(connection: Arc<dyn Connection>) -> Result<CRUDRepository<datasources::Row>> {
        let address_attribute = Arc::new(super::addressAttributesRepository::address_attributes_row_repository(Arc::clone(&connection))?);
        let label = Arc::new(super::labelsRepository::labels_row_repository(Arc::clone(&connection))?);
        let address_label = Arc::new(super::addressLabelsRepository::address_labels_row_repository(Arc::clone(&connection))?);
        let address_type = Arc::new(super::addressTypesRepository::address_types_row_repository(Arc::clone(&connection))?);
        let options = AddressesRepository::options()?;
        let mut repo = CRUDRepository::<datasources::Row>::new(Arc::clone(&connection), options)?;
        repo.add_enriched(Enrichment::new("attributes", "id", "address_id", Some("value".into()), EnrichmentPropertyType::Dictionary).with_dictionary_key("key"), Arc::clone(&address_attribute), None);
        repo.add_linked(Enrichment::new("labels", "id", "id", Some("name".into()), EnrichmentPropertyType::List).linked(Association::new("address_id", "label_id")), Arc::clone(&label), Arc::clone(&address_label) as Arc<dyn ICRUDRepository<_>>, None);
        repo.add_enriched(Enrichment::new("address_type_name", "address_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), Arc::clone(&address_type), None);
        repo.add_enriched(Enrichment::new("description", "address_type_id", "id", Some("description".into()), EnrichmentPropertyType::Object), Arc::clone(&address_type), None);
        Ok(repo)
}
