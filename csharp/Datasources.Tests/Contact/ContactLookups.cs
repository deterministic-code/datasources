namespace Datasources.Tests.Contact;

internal sealed record ContactLookups(
    long ContactSourceId,
    long ContactTypeId,
    long AddressTypeId,
    long PhoneTypeId);
