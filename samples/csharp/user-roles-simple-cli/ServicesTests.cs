using Backend.Types.Datasource;
using Backend.Types.View;
using Datasources;
using Datasources.Sqlite;

namespace UserRolesSimpleCli.Tests;

public sealed class ServicesTests
{
    [Fact]
    public async Task RoundTripsAUser()
    {
        var connection = new SqliteDriver().Connection(new Dictionary<string, string?>
        {
            ["DATASOURCE_URL"] = "sqlite:///:memory:",
        });
        await connection.Open();
        await connection.CreateCommand().Execute(Native.N("""
            CREATE TABLE users (
                id INTEGER PRIMARY KEY,
                uuid TEXT NOT NULL DEFAULT '00000000-0000-0000-0000-000000000000',
                username TEXT NOT NULL,
                password TEXT NOT NULL,
                is_enabled INTEGER NOT NULL DEFAULT 1,
                created TEXT NOT NULL DEFAULT '2020-01-01T00:00:00.000Z',
                updated BLOB NOT NULL DEFAULT X'00'
            )
            """));
        var repo = new UserBasesRepository(connection);
        var service = new UsersService(repo);
        var created = await service.Create(new UserBaseCreate { Username = "ada", Password = "secret" });

        var found = Assert.Single(await service.GetByUsername("ada"));
        Assert.Equal(created.Id, found.Id);
        Assert.Equal("ada", Assert.Single(await service.GetUsernameById(created.Id)));
        Assert.Equal(created.Id, (await service.GetSingleByUuid(found.Uuid))!.Id);
        Assert.Contains(await service.GetByIsEnabled(true), row => row.Id == created.Id);
        Assert.Contains(await service.GetByGreaterThanId(0), row => row.Id == created.Id);

        created.Username = "ada-v2";
        var updated = await service.UpdateBy(created);
        Assert.Equal(1, updated.RowsAffected);
        Assert.Equal(created.Id, Assert.Single(await service.GetByUsername("ada-v2")).Id);

        var deleted = await service.DeleteByUsername("ada-v2");
        Assert.Equal(1, deleted.RowsAffected);
        Assert.Empty(await service.GetByUsername("ada-v2"));
    }
}
