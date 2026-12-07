using Backend.Types.Datasource;
using Backend.Types.View;
using Datasources;
using Datasources.Sqlite;

namespace ComplexGameRest.Tests;

public sealed class ServicesTests
{
    [Fact]
    public async Task RoundTripsARole()
    {
        var connection = new SqliteDriver().Connection(new Dictionary<string, string?>
        {
            ["DATASOURCE_URL"] = "sqlite:///:memory:",
        });
        await connection.Open();
        await connection.CreateCommand().Execute(Native.N("""
            CREATE TABLE roles (
                id INTEGER PRIMARY KEY,
                uuid TEXT,
                created TEXT,
                updated TEXT NOT NULL DEFAULT '2020-01-01T00:00:00.000Z',
                version BLOB NOT NULL DEFAULT x'00',
                name TEXT NOT NULL,
                description TEXT,
                is_enabled INTEGER NOT NULL DEFAULT 1
            )
            """));
        var repo = new RolesRepository(connection);
        var service = new RolesService(repo);
        var created = await service.Create(new RoleCreate { Name = "admin", Description = "all" });

        var found = Assert.Single(await service.GetByName("admin"));
        Assert.Equal(created.Id, found.Id);
        Assert.Equal("admin", Assert.Single(await service.GetNameById(created.Id)));
        Assert.Equal(created.Id, (await service.GetSingleByUuid(found.Uuid))!.Id);
        Assert.Contains(await service.GetByIsEnabled(true), row => row.Id == created.Id);
        Assert.Contains(await service.GetByGreaterThanId(0), row => row.Id == created.Id);

        var stale = created.Version.ToArray();
        created.Name = "owner";
        var updated = await service.UpdateBy(created);
        Assert.Equal(1, updated.RowsAffected);
        Assert.Equal(created.Id, Assert.Single(await service.GetByName("owner")).Id);

        created.Version = [1];
        await repo.Update(created);
        created.Version = stale;
        created.Name = "stale";
        var error = await Assert.ThrowsAsync<DatasourceException>(() => service.UpdateBy(created));
        Assert.Contains("Update affected 0 rows", error.Message);

        var current = Assert.Single(await service.GetByName("owner"));
        current.Name = "lead";
        var retry = await service.UpdateBy(current);
        Assert.Equal(1, retry.RowsAffected);
        Assert.Equal(created.Id, Assert.Single(await service.GetByName("lead")).Id);

        var deleted = await service.DeleteByName("lead");
        Assert.Equal(1, deleted.RowsAffected);
        Assert.Empty(await service.GetByName("lead"));
    }
}
