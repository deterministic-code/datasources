using Backend.Types.Datasource;
using Backend.Types.View;
using Datasources;
using Datasources.Sqlite;

namespace Outliers.Tests;

public sealed class ServicesTests
{
    [Fact]
    public async Task RoundTripsANode()
    {
        var connection = new SqliteDriver().Connection(new Dictionary<string, string?>
        {
            ["DATASOURCE_URL"] = "sqlite:///:memory:",
        });
        await connection.Open();
        await connection.CreateCommand().Execute(Native.N("""
            CREATE TABLE nodes (
                id INTEGER PRIMARY KEY,
                value TEXT NOT NULL
            )
            """));
        var repo = new NodesRepository(connection);
        var service = new NodesService(repo);
        var created = await service.Create(new NodeCreate { Value = "core" });

        var found = await service.GetByValue("core");
        Assert.Equal(created.Id, Assert.Single(found).Id);
        Assert.Equal("core", Assert.Single(await service.GetValueById(created.Id)));
        Assert.Contains(await service.GetByGreaterThanId(0), row => row.Id == created.Id);

        created.Value = "hub";
        var updated = await service.UpdateBy(created);
        Assert.Equal(1, updated.RowsAffected);
        Assert.Equal(created.Id, Assert.Single(await service.GetByValue("hub")).Id);

        var deleted = await service.DeleteByValue("hub");
        Assert.Equal(1, deleted.RowsAffected);
        Assert.Empty(await service.GetByValue("hub"));
    }
}
