using Datasources;
using Datasources.Sqlite;

namespace Datasources.Sqlite.Tests;

[Collection("DatasourceFactory")]
public class FlatToNestedRowSchemaIntegrationTests
{
    public FlatToNestedRowSchemaIntegrationTests()
    {
        DatasourceFactory.Reset();
        Environment.SetEnvironmentVariable("PROVIDER", "sqlite");
        Environment.SetEnvironmentVariable("DATASOURCE_URL", "sqlite:///:memory:");
        Environment.SetEnvironmentVariable("INSTALLED_PROVIDERS", "sqlite");
    }

    [Fact]
    public async Task EmptyRowSchemaCannotJoinWithoutTheSourceKey()
    {
        var ds = Datasource.Default;
        var connection = await ds.CreateConnection();
        await connection.Open();
        var command = connection.CreateCommand();
        await command.Execute(new Native("CREATE TABLE contacts (id INTEGER PRIMARY KEY, first_name TEXT)"));
        await command.Execute(new Native("CREATE TABLE addresses (id INTEGER PRIMARY KEY, contact_id INTEGER, city TEXT)"));
        await command.Execute(new Native("INSERT INTO contacts (id, first_name) VALUES (1, 'First1'), (2, 'First2')"));
        await command.Execute(new Native("INSERT INTO addresses (id, contact_id, city) VALUES (1, 1, 'Town'), (2, 1, 'Other')"));
        var empty = new Schema(new Dictionary<string, SchemaColumn>());
        var contacts = new CRUDRepository<Row>(connection, new()
        {
            Entity = "Contact",
            Ids = ["id"],
            EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["Contact"] = "contacts" }),
            Schema = empty,
        });
        var addresses = new CRUDRepository<Row>(connection, new()
        {
            Entity = "Address",
            Ids = ["id"],
            EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["Address"] = "addresses" }),
            Schema = empty,
        });
        contacts.AddEnriched(
            new("addresses", "id", "contactId", Type: EnrichmentPropertyType.List),
            addresses,
            new FlatToNestedEnrichmentStrategy<Row>(contacts));
        await Assert.ThrowsAsync<KeyNotFoundException>(async () =>
            await contacts.Read(new WhereText("id IN (1, 2)")).ToListAsync());
    }
}
