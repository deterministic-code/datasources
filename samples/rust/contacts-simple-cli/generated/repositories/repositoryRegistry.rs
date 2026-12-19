use datasources::{Datasource, RepositoryFactory};
use std::sync::Arc;

pub fn register(factory: &RepositoryFactory) {
    factory.register_generated::<super::addressesRepository::AddressesRepository>("Address", "addresses");
    factory.register_generated::<super::addressAttributesRepository::AddressAttributesRepository>("AddressAttribute", "address_attributes");
    factory.register_generated::<super::addressLabelsRepository::AddressLabelsRepository>("AddressLabel", "address_labels");
    factory.register_generated::<super::addressTypesRepository::AddressTypesRepository>("AddressType", "address_types");
    factory.register_generated::<super::contactsRepository::ContactsRepository>("Contact", "contacts");
    factory.register_generated::<super::contactAttributesRepository::ContactAttributesRepository>("ContactAttribute", "contact_attributes");
    factory.register_generated::<super::contactLabelsRepository::ContactLabelsRepository>("ContactLabel", "contact_labels");
    factory.register_generated::<super::emailsRepository::EmailsRepository>("Email", "emails");
    factory.register_generated::<super::emailAttributesRepository::EmailAttributesRepository>("EmailAttribute", "email_attributes");
    factory.register_generated::<super::emailLabelsRepository::EmailLabelsRepository>("EmailLabel", "email_labels");
    factory.register_generated::<super::emailTypesRepository::EmailTypesRepository>("EmailType", "email_types");
    factory.register_generated::<super::gendersRepository::GendersRepository>("Gender", "genders");
    factory.register_generated::<super::labelsRepository::LabelsRepository>("Label", "labels");
    factory.register_generated::<super::phonesRepository::PhonesRepository>("Phone", "phones");
    factory.register_generated::<super::phoneAttributesRepository::PhoneAttributesRepository>("PhoneAttribute", "phone_attributes");
    factory.register_generated::<super::phoneLabelsRepository::PhoneLabelsRepository>("PhoneLabel", "phone_labels");
    factory.register_generated::<super::phoneTypesRepository::PhoneTypesRepository>("PhoneType", "phone_types");
}

datasources::bind_repositories!(register);

pub trait Repositories {
    fn addresses(&self) -> Arc<super::addressesRepository::AddressesRepository>;
    fn address_attributes(&self) -> Arc<super::addressAttributesRepository::AddressAttributesRepository>;
    fn address_labels(&self) -> Arc<super::addressLabelsRepository::AddressLabelsRepository>;
    fn address_types(&self) -> Arc<super::addressTypesRepository::AddressTypesRepository>;
    fn contacts(&self) -> Arc<super::contactsRepository::ContactsRepository>;
    fn contact_attributes(&self) -> Arc<super::contactAttributesRepository::ContactAttributesRepository>;
    fn contact_labels(&self) -> Arc<super::contactLabelsRepository::ContactLabelsRepository>;
    fn emails(&self) -> Arc<super::emailsRepository::EmailsRepository>;
    fn email_attributes(&self) -> Arc<super::emailAttributesRepository::EmailAttributesRepository>;
    fn email_labels(&self) -> Arc<super::emailLabelsRepository::EmailLabelsRepository>;
    fn email_types(&self) -> Arc<super::emailTypesRepository::EmailTypesRepository>;
    fn genders(&self) -> Arc<super::gendersRepository::GendersRepository>;
    fn labels(&self) -> Arc<super::labelsRepository::LabelsRepository>;
    fn phones(&self) -> Arc<super::phonesRepository::PhonesRepository>;
    fn phone_attributes(&self) -> Arc<super::phoneAttributesRepository::PhoneAttributesRepository>;
    fn phone_labels(&self) -> Arc<super::phoneLabelsRepository::PhoneLabelsRepository>;
    fn phone_types(&self) -> Arc<super::phoneTypesRepository::PhoneTypesRepository>;
}

impl Repositories for Arc<dyn Datasource> {
    datasources::repository_getter!(addresses, addressesRepository::AddressesRepository);
    datasources::repository_getter!(address_attributes, addressAttributesRepository::AddressAttributesRepository);
    datasources::repository_getter!(address_labels, addressLabelsRepository::AddressLabelsRepository);
    datasources::repository_getter!(address_types, addressTypesRepository::AddressTypesRepository);
    datasources::repository_getter!(contacts, contactsRepository::ContactsRepository);
    datasources::repository_getter!(contact_attributes, contactAttributesRepository::ContactAttributesRepository);
    datasources::repository_getter!(contact_labels, contactLabelsRepository::ContactLabelsRepository);
    datasources::repository_getter!(emails, emailsRepository::EmailsRepository);
    datasources::repository_getter!(email_attributes, emailAttributesRepository::EmailAttributesRepository);
    datasources::repository_getter!(email_labels, emailLabelsRepository::EmailLabelsRepository);
    datasources::repository_getter!(email_types, emailTypesRepository::EmailTypesRepository);
    datasources::repository_getter!(genders, gendersRepository::GendersRepository);
    datasources::repository_getter!(labels, labelsRepository::LabelsRepository);
    datasources::repository_getter!(phones, phonesRepository::PhonesRepository);
    datasources::repository_getter!(phone_attributes, phoneAttributesRepository::PhoneAttributesRepository);
    datasources::repository_getter!(phone_labels, phoneLabelsRepository::PhoneLabelsRepository);
    datasources::repository_getter!(phone_types, phoneTypesRepository::PhoneTypesRepository);
}
