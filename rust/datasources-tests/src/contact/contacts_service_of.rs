use super::contact_columns::{columns, contact_entity, references, snake};
use datasources::converters::{MetaDataRowTypeConverter, RowTypeConverter};
use datasources::{
    as_readonly, CRUDRepository, CRUDRepositoryOptions, CommandMiddleware, Connection,
    ICRUDRepository, Mapper, Row, RowTypeConverters,
};
use std::collections::HashMap;
use std::sync::Arc;

fn stamp_columns() -> HashMap<String, String> {
    HashMap::from([
        ("Uuid".into(), "uuid".into()),
        ("Created".into(), "datetime".into()),
        ("Updated".into(), "datetime".into()),
        ("Version".into(), "binary".into()),
    ])
}

fn open(
    connection: Arc<dyn Connection>,
    entity: &str,
    _names: &[&str],
    contact: bool,
    middleware: Option<Arc<dyn CommandMiddleware>>,
    types: fn() -> RowTypeConverters,
) -> CRUDRepository {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = entity.into();
    options.ids = vec!["Id".into()];
    options.entity_mapper = Some(if contact {
        Arc::new(contact_entity()) as Arc<dyn Mapper<String, String> + Send + Sync>
    } else {
        Arc::new(snake())
    });
    options.property_mappings = Some(std::sync::Arc::new(columns()));
    options.row_converter =
        Some(RowTypeConverter::from(types(), &stamp_columns()));
    options.object_converter = Some(Box::new(
        MetaDataRowTypeConverter::new()
            .with_references(references(), Box::new(columns())),
    ));
    let repo = CRUDRepository::<Row>::new(connection, options).expect("contacts repo");
    if let Some(middleware) = middleware {
        repo.add_middleware(middleware);
    }
    repo
}

fn repo(
    connection: Arc<dyn Connection>,
    entity: &str,
    names: &[&str],
    middleware: Option<Arc<dyn CommandMiddleware>>,
    types: fn() -> RowTypeConverters,
) -> Arc<dyn ICRUDRepository> {
    Arc::new(open(connection, entity, names, false, middleware, types))
}

pub fn contacts_service_of(
    connection: Arc<dyn Connection>,
    middleware: Option<Arc<dyn CommandMiddleware>>,
    types: fn() -> RowTypeConverters,
) -> CRUDRepository {
    let base = [
        "Id",
        "Uuid",
        "Created",
        "Updated",
        "Version",
        "ContactSource",
        "ContactType",
        "FirstName",
        "LastName",
        "Email",
        "Notes",
    ];
    let named = [
        "Id",
        "Uuid",
        "Created",
        "Updated",
        "Version",
        "Name",
        "Description",
    ];
    let address = [
        "Id",
        "Uuid",
        "Created",
        "Updated",
        "Version",
        "Contact",
        "AddressType",
        "Line1",
        "Line2",
        "City",
        "Region",
        "PostalCode",
        "Country",
    ];
    let phone = [
        "Id",
        "Uuid",
        "Created",
        "Updated",
        "Version",
        "Contact",
        "PhoneType",
        "Number",
    ];
    let address_types = as_readonly(repo(
        connection.clone(),
        "AddressType",
        &named,
        middleware.clone(),
        types,
    ));
    let phone_types = as_readonly(repo(
        connection.clone(),
        "PhoneType",
        &named,
        middleware.clone(),
        types,
    ));
    let mut addresses_repo = open(
        connection.clone(),
        "Address",
        &address,
        false,
        middleware.clone(),
        types,
    );
    addresses_repo.add_enriched(
        datasources::Enrichment::new(
            "AddressType",
            "AddressType",
            "Id",
            None,
            datasources::EnrichmentPropertyType::Object,
        ),
        address_types,
        None,
    );
    let mut phones_repo = open(
        connection.clone(),
        "Phone",
        &phone,
        false,
        middleware.clone(),
        types,
    );
    phones_repo.add_enriched(
        datasources::Enrichment::new(
            "PhoneType",
            "PhoneType",
            "Id",
            None,
            datasources::EnrichmentPropertyType::Object,
        ),
        phone_types,
        None,
    );
    let mut contacts = open(
        connection.clone(),
        "Contact",
        &base,
        true,
        middleware.clone(),
        types,
    );
    contacts
        .add_enriched(
            datasources::Enrichment::new(
                "ContactType",
                "ContactType",
                "Id",
                None,
                datasources::EnrichmentPropertyType::Object,
            ),
            as_readonly(repo(
                connection.clone(),
                "ContactType",
                &named,
                middleware.clone(),
                types,
            )),
            None,
        )
        .add_enriched(
            datasources::Enrichment::new(
                "ContactSource",
                "ContactSource",
                "Id",
                None,
                datasources::EnrichmentPropertyType::Object,
            ),
            as_readonly(repo(
                connection.clone(),
                "ContactSource",
                &named,
                middleware.clone(),
                types,
            )),
            None,
        )
        .add_enriched(
            datasources::Enrichment::new(
                "Addresses",
                "Id",
                "Contact",
                None,
                datasources::EnrichmentPropertyType::List,
            ),
            Arc::new(addresses_repo),
            None,
        )
        .add_enriched(
            datasources::Enrichment::new(
                "Phones",
                "Id",
                "Contact",
                None,
                datasources::EnrichmentPropertyType::List,
            ),
            Arc::new(phones_repo),
            None,
        );
    contacts
}
