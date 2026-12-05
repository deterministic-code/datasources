using Backend.Types.View;
using Datasources;
using Datasources.Sqlite;

namespace ContactsCrudEnrichedMediumRest.Tests;

public sealed class ServicesTests
{
    [Fact]
    public async Task RoundTripsALegacyContact()
    {
        var connection = new SqliteDriver().Connection(new Dictionary<string, string?>
        {
            ["DATASOURCE_URL"] = "sqlite:///:memory:",
        });
        await connection.Open();
        await connection.CreateCommand().Execute(Native.N("""
            CREATE TABLE OldContactsTbl (
                CntID TEXT PRIMARY KEY,
                FirstNm TEXT NOT NULL,
                LastNm TEXT NOT NULL,
                EmailAddr TEXT,
                ImpDate TEXT
            )
            """));
        var repo = new LegacyContactsRepository(connection);
        var service = new LegacyContactsService(repo);
        var created = await repo.Create(new LegacyContact
        {
            Key = "ada",
            FirstName = "Ada",
            LastName = "Lovelace",
            Email = "ada@example.com",
        });

        var found = await service.GetByEmail("ada@example.com");
        Assert.Equal(created.Key, Assert.Single(found).Key);
        Assert.Equal(created.Key, Assert.Single(await service.GetByFirstNameAndLastName("Ada", "Lovelace")).Key);

        var updated = await service.UpdateSetFirstNameByEmail("Augusta", "ada@example.com");
        Assert.Equal(1, updated.RowsAffected);
        Assert.Equal("Augusta", Assert.Single(await service.GetByEmail("ada@example.com")).FirstName);

        var deleted = await service.DeleteByEmail("ada@example.com");
        Assert.Equal(1, deleted.RowsAffected);
        Assert.Empty(await service.GetByEmail("ada@example.com"));
    }
}
