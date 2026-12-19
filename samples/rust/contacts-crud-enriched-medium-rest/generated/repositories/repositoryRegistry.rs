use datasources::{Datasource, RepositoryFactory};
use std::sync::Arc;

pub fn register(factory: &RepositoryFactory) {
    factory.register_generated::<super::addressesRepository::AddressesRepository>("Address", "addresses");
    factory.register_generated::<super::addressTypesRepository::AddressTypesRepository>("AddressType", "address_types");
    factory.register_generated::<super::contactsRepository::ContactsRepository>("Contact", "contacts");
    factory.register_generated::<super::contactChangeLogsRepository::ContactChangeLogsRepository>("ContactChangeLog", "contact_change_logs");
    factory.register_generated::<super::contactGroupsRepository::ContactGroupsRepository>("ContactGroup", "contact_groups");
    factory.register_generated::<super::contactGroupMembersRepository::ContactGroupMembersRepository>("ContactGroupMember", "contact_group_members");
    factory.register_generated::<super::contactPreferencesRepository::ContactPreferencesRepository>("ContactPreference", "contact_preferences");
    factory.register_generated::<super::contactSettingsRepository::ContactSettingsRepository>("ContactSetting", "contact_settings");
    factory.register_generated::<super::contactSourcesRepository::ContactSourcesRepository>("ContactSource", "contact_sources");
    factory.register_generated::<super::legacyContactsRepository::LegacyContactsRepository>("LegacyContact", "legacy_contacts");
    factory.register_generated::<super::phonesRepository::PhonesRepository>("Phone", "phones");
    factory.register_generated::<super::phoneTypesRepository::PhoneTypesRepository>("PhoneType", "phone_types");
}

datasources::bind_repositories!(register);

pub trait Repositories {
    fn addresses(&self) -> Arc<super::addressesRepository::AddressesRepository>;
    fn address_types(&self) -> Arc<super::addressTypesRepository::AddressTypesRepository>;
    fn contacts(&self) -> Arc<super::contactsRepository::ContactsRepository>;
    fn contact_change_logs(&self) -> Arc<super::contactChangeLogsRepository::ContactChangeLogsRepository>;
    fn contact_groups(&self) -> Arc<super::contactGroupsRepository::ContactGroupsRepository>;
    fn contact_group_members(&self) -> Arc<super::contactGroupMembersRepository::ContactGroupMembersRepository>;
    fn contact_preferences(&self) -> Arc<super::contactPreferencesRepository::ContactPreferencesRepository>;
    fn contact_settings(&self) -> Arc<super::contactSettingsRepository::ContactSettingsRepository>;
    fn contact_sources(&self) -> Arc<super::contactSourcesRepository::ContactSourcesRepository>;
    fn legacy_contacts(&self) -> Arc<super::legacyContactsRepository::LegacyContactsRepository>;
    fn phones(&self) -> Arc<super::phonesRepository::PhonesRepository>;
    fn phone_types(&self) -> Arc<super::phoneTypesRepository::PhoneTypesRepository>;
}

impl Repositories for Arc<dyn Datasource> {
    datasources::repository_getter!(addresses, addressesRepository::AddressesRepository);
    datasources::repository_getter!(address_types, addressTypesRepository::AddressTypesRepository);
    datasources::repository_getter!(contacts, contactsRepository::ContactsRepository);
    datasources::repository_getter!(contact_change_logs, contactChangeLogsRepository::ContactChangeLogsRepository);
    datasources::repository_getter!(contact_groups, contactGroupsRepository::ContactGroupsRepository);
    datasources::repository_getter!(contact_group_members, contactGroupMembersRepository::ContactGroupMembersRepository);
    datasources::repository_getter!(contact_preferences, contactPreferencesRepository::ContactPreferencesRepository);
    datasources::repository_getter!(contact_settings, contactSettingsRepository::ContactSettingsRepository);
    datasources::repository_getter!(contact_sources, contactSourcesRepository::ContactSourcesRepository);
    datasources::repository_getter!(legacy_contacts, legacyContactsRepository::LegacyContactsRepository);
    datasources::repository_getter!(phones, phonesRepository::PhonesRepository);
    datasources::repository_getter!(phone_types, phoneTypesRepository::PhoneTypesRepository);
}
