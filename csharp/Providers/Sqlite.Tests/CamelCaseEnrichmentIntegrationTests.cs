using Datasources;
using Datasources.Sqlite;

namespace Datasources.Sqlite.Tests;

[Collection("DatasourceFactory")]
public class CamelCaseEnrichmentIntegrationTests
{
    public CamelCaseEnrichmentIntegrationTests()
    {
        DatasourceFactory.Reset();
        Environment.SetEnvironmentVariable("PROVIDER", "sqlite");
        Environment.SetEnvironmentVariable("DATASOURCE_URL", "sqlite:///:memory:");
        Environment.SetEnvironmentVariable("INSTALLED_PROVIDERS", "sqlite");
    }

    sealed class Contact
    {
        public long id { get; set; }
        public List<Address> addresses { get; set; } = [];
    }

    sealed class Address
    {
        public long id { get; set; }
        public string uuid { get; set; } = "";
        public DateTime created { get; set; }
        public DateTime updated { get; set; }
        public byte[] version { get; set; } = [];
        public long contactId { get; set; }
        public long addressTypeId { get; set; }
        public string line1 { get; set; } = "";
        public string city { get; set; } = "";
    }

    [Fact]
    public async Task DefaultEnrichmentFillsCamelCaseAddresses()
    {
        var ds = Datasource.Default;
        var connection = await ds.CreateConnection();
        await connection.Open();
        var command = connection.CreateCommand();
        await command.Execute(new Native("CREATE TABLE contacts (id INTEGER PRIMARY KEY, name TEXT)"));
        await command.Execute(new Native("CREATE TABLE addresses (id INTEGER PRIMARY KEY, uuid TEXT, created TEXT, updated TEXT, version BLOB, contact_id INTEGER, address_type_id INTEGER, line1 TEXT, city TEXT)"));
        await command.Execute(new Native("INSERT INTO contacts (id, name) VALUES (1, 'a')"));
        await command.Execute(new Native("INSERT INTO addresses (id, uuid, created, updated, version, contact_id, address_type_id, line1, city) VALUES (1, 'u1', '2024-01-01', '2024-01-01', x'01', 1, 1, 'one', 'Town'), (2, 'u2', '2024-01-01', '2024-01-01', x'01', 1, 1, 'two', 'Town')"));
        var addressesRepo = new BulkCRUDRepository<Address>(
            connection,
            new()
            {
                Entity = "Address",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["Address"] = "addresses" }),
                PropertyMappings = new DictionaryMapper<string>(new Dictionary<string, string>
                {
                    ["contactId"] = "contact_id",
                    ["addressTypeId"] = "address_type_id",
                }),
            },
            new BatchCommandIBulkWriteStrategy<Address>());
        var loadedAddresses = await addressesRepo.Read().ToListAsync();
        Assert.Equal(2, loadedAddresses.Count);
        Assert.All(loadedAddresses, address => Assert.Equal(1, address.contactId));
        var contactsRepo = new CRUDRepository<Contact>(connection, new()
        {
            Entity = "Contact",
            EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["Contact"] = "contacts" }),
        });
        contactsRepo.AddEnriched(
            new("addresses", "id", "contactId", Type: EnrichmentPropertyType.List),
            addressesRepo,
            new DefaultReadonlyEnrichmentStrategy<Contact>());
        var loaded = Assert.Single(await contactsRepo.Read().ToListAsync());
        Assert.Equal(1, loaded.id);
        Assert.Equal(2, loaded.addresses.Count);
        var byText = Assert.Single(await contactsRepo.Read(new WhereText("id IN (1)")).ToListAsync());
        Assert.Equal(2, byText.addresses.Count);
        var bulk = new BulkCRUDRepository<Contact>(connection, new()
        {
            Entity = "Contact",
            EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["Contact"] = "contacts" }),
        });
        bulk.AddEnriched(
            new("addresses", "id", "contactId", Type: EnrichmentPropertyType.List),
            addressesRepo,
            new DefaultReadonlyEnrichmentStrategy<Contact>());
        var fromBulk = Assert.Single(await Collect(bulk.Read(new WhereText("id IN (1)"))));
        Assert.Equal(2, fromBulk.addresses.Count);
    }

    static async Task<List<T>> Collect<T>(IAsyncEnumerable<T> items)
    {
        var list = new List<T>();
        await foreach (var item in items) list.Add(item);
        return list;
    }
}
