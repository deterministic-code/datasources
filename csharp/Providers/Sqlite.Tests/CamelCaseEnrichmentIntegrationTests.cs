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
        public int id { get; set; }
        public List<Address> addresses { get; set; } = [];
        public List<Phone> phones { get; set; } = [];
        public Dictionary<string, string> settings { get; set; } = [];
    }

    sealed class StoreContact
    {
        public int id { get; set; }
        public string uuid { get; set; } = "";
        public DateTime created { get; set; }
        public DateTime updated { get; set; }
        public byte[] version { get; set; } = [];
        public int contactSourceId { get; set; }
        public string firstName { get; set; } = "";
        public string lastName { get; set; } = "";
        public string email { get; set; } = "";
        public string notes { get; set; } = "";
        public List<Address> addresses { get; set; } = [];
        public List<Phone> phones { get; set; } = [];
        public Dictionary<string, string> settings { get; set; } = [];
    }

    sealed class Address
    {
        public int id { get; set; }
        public string uuid { get; set; } = "";
        public DateTime created { get; set; }
        public DateTime updated { get; set; }
        public byte[] version { get; set; } = [];
        public int contactId { get; set; }
        public int addressTypeId { get; set; }
        public string line1 { get; set; } = "";
        public string city { get; set; } = "";
    }

    sealed class Phone
    {
        public int id { get; set; }
        public int contactId { get; set; }
        public string number { get; set; } = "";
    }

    sealed class Setting
    {
        public int contactId { get; set; }
        public string key { get; set; } = "";
        public string value { get; set; } = "";
    }

    [Fact]
    public async Task DefaultEnrichmentFillsPerfStoreAddresses()
    {
        var path = Path.GetFullPath(Path.Combine(
            AppContext.BaseDirectory,
            "../../../../../../scripts/artifacts/perf/stores/contacts_crud_enriched_medium_rest_csharp_sqlite_batch.db"));
        if (!File.Exists(path))
            return;
        var ds = Datasource.Default;
        var connection = await ds.CreateConnection();
        // Datasource.Default uses :memory: from ctor env; open the store file instead.
        await connection.Close();
        var file = DatasourceFactory.Create(new Dictionary<string, string?>
        {
            ["PROVIDER"] = "sqlite",
            ["DATASOURCE_URL"] = $"sqlite:///{path}",
        });
        await using var store = file;
        var opened = await store.CreateConnection();
        await opened.Open();
        CRUDRepositoryOptions<Address> addressOptions = new()
        {
            Entity = "Address",
            EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["Address"] = "addresses" }),
            PropertyMappings = new DictionaryMapper<string>(new Dictionary<string, string>
            {
                ["contactId"] = "contact_id",
                ["addressTypeId"] = "address_type_id",
            }),
        };
        var addressesRepo = new BulkCRUDRepository<Address>(opened, addressOptions, new BatchCommandIBulkWriteStrategy<Address>());
        var loadedAddresses = await addressesRepo.Read().ToListAsync();
        Assert.Equal(200, loadedAddresses.Count);
        Assert.Equal(1, loadedAddresses[0].contactId);
        var phonesRepo = new BulkCRUDRepository<Phone>(
            opened,
            new()
            {
                Entity = "Phone",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["Phone"] = "phones" }),
                PropertyMappings = new DictionaryMapper<string>(new Dictionary<string, string>
                {
                    ["contactId"] = "contact_id",
                    ["phoneTypeId"] = "phone_type_id",
                }),
            },
            new BatchCommandIBulkWriteStrategy<Phone>());
        var settingsRepo = new BulkCRUDRepository<Setting>(
            opened,
            new()
            {
                Entity = "ContactSettings",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["ContactSettings"] = "contact_settings" }),
                PropertyMappings = new DictionaryMapper<string>(new Dictionary<string, string> { ["contactId"] = "contact_id" }),
                Ids = ["contactId", "key"],
            },
            new BatchCommandIBulkWriteStrategy<Setting>());
        var contactsRepo = new BulkCRUDRepository<StoreContact>(
            opened,
            new()
            {
                Entity = "Contact",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["Contact"] = "contacts" }),
                PropertyMappings = new DictionaryMapper<string>(new Dictionary<string, string>
                {
                    ["contactSourceId"] = "contact_source_id",
                    ["firstName"] = "first_name",
                    ["lastName"] = "last_name",
                }),
            },
            new BatchCommandIBulkWriteStrategy<StoreContact>());
        var strategy = new DefaultReadonlyEnrichmentStrategy<StoreContact>();
        contactsRepo.AddEnriched(new("addresses", "id", "contactId", Type: EnrichmentPropertyType.List), addressesRepo, strategy);
        contactsRepo.AddEnriched(new("phones", "id", "contactId", Type: EnrichmentPropertyType.List), phonesRepo, strategy);
        contactsRepo.AddEnriched(new("settings", "id", "contactId", "value", EnrichmentPropertyType.Dictionary, DictionaryKey: "key"), settingsRepo, strategy);
        var ids = new WhereText("id IN (4,7,14,5,12,9,17,1,11,18)");
        var range = new WhereText("id > 0 AND id <= 10");
        var firstName = new WhereText(
            "first_name IN ('First4','First7','First14','First5','First12','First9','First17','First1','First11','First18')");
        for (var round = 0; round < 2; round++)
        {
            foreach (var where in new IWhere[] { ids, range, firstName })
            {
                var loaded = await Collect(contactsRepo.Read(where));
                Assert.Equal(10, loaded.Count);
                Assert.All(loaded, contact =>
                {
                    Assert.Equal(10, contact.addresses.Count);
                    Assert.Equal(10, contact.phones.Count);
                Assert.Equal(10, contact.settings.Count);
            });
            }
        }
        var joinRepo = new BulkCRUDRepository<StoreContact>(
            opened,
            new()
            {
                Entity = "Contact",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string>
                {
                    ["Contact"] = "contacts",
                    ["StoreContact"] = "contacts",
                    ["Address"] = "addresses",
                    ["Phone"] = "phones",
                    ["Setting"] = "contact_settings",
                }),
                PropertyMappings = new DictionaryMapper<string>(new Dictionary<string, string>
                {
                    ["contactSourceId"] = "contact_source_id",
                    ["firstName"] = "first_name",
                    ["lastName"] = "last_name",
                    ["contactId"] = "contact_id",
                    ["addressTypeId"] = "address_type_id",
                    ["phoneTypeId"] = "phone_type_id",
                }),
            },
            new BatchCommandIBulkWriteStrategy<StoreContact>());
        joinRepo.AddEnriched(
            new("addresses", "id", "contactId", Type: EnrichmentPropertyType.List),
            addressesRepo,
            new FlatToNestedEnrichmentStrategy<StoreContact>(joinRepo));
        joinRepo.AddEnriched(
            new("phones", "id", "contactId", Type: EnrichmentPropertyType.List),
            phonesRepo,
            new FlatToNestedEnrichmentStrategy<StoreContact>(joinRepo));
        joinRepo.AddEnriched(
            new("settings", "id", "contactId", "value", EnrichmentPropertyType.Dictionary, DictionaryKey: "key"),
            settingsRepo,
            new FlatToNestedEnrichmentStrategy<StoreContact>(joinRepo));
        var nested = await Collect(joinRepo.Read(ids));
        Assert.Equal(10, nested.Count);
        Assert.All(nested, contact => Assert.Equal(10, contact.addresses.Count));
        var after = await Collect(contactsRepo.Read(ids));
        Assert.Equal(10, after.Count);
        Assert.All(after, contact => Assert.Equal(10, contact.addresses.Count));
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
