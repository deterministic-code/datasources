using Datasources;
using Datasources.Sqlite;
using static Datasources.Cmp;

namespace Datasources.Sqlite.Tests;

public class OptimisticConcurrencyServiceIntegrationTests
{
    sealed class Account
    {
        public long Id { get; set; }
        public long Version { get; set; }
        public string Name { get; set; } = "";
    }

    sealed class Stamp
    {
        public long Id { get; set; }
        public byte[] Version { get; set; } = [];
        public string Name { get; set; } = "";
    }

    sealed class AccountsService
    {
        readonly ICRUDRepository<Account> repository;

        public AccountsService(ICRUDRepository<Account> repository) => this.repository = repository;

        public async Task<Response> UpdateBy(Account item)
        {
            var expected = item.Version;
            item.Version += 1;
            var response = await repository.Update(item, new Where("Id", eq, Value.From(item.Id)).And("Version", eq, Value.From(expected)), new CRUDWriteOptions { RequireOneRow = true });
            return response.RowsAffected == 1 ? response : throw new DatasourceException($"Update affected {response.RowsAffected} rows");
        }

        public async Task<Response> DeleteBy(Account item)
        {
            var response = await repository.Delete(item, new Where("Id", eq, Value.From(item.Id)).And("Version", eq, Value.From(item.Version)), new CRUDWriteOptions { RequireOneRow = true });
            return response.RowsAffected == 1 ? response : throw new DatasourceException($"Delete affected {response.RowsAffected} rows");
        }
    }

    sealed class StampsService
    {
        readonly ICRUDRepository<Stamp> repository;

        public StampsService(ICRUDRepository<Stamp> repository) => this.repository = repository;

        public async Task<Response> UpdateBy(Stamp item)
        {
            var expected = item.Version;
            var response = await repository.Update(item, new Where("Id", eq, Value.From(item.Id)).And("Version", eq, Value.From(expected)), new CRUDWriteOptions { RequireOneRow = true });
            return response.RowsAffected == 1 ? response : throw new DatasourceException($"Update affected {response.RowsAffected} rows");
        }
    }

    static async Task<(IConnection Connection, CRUDRepository<Account> Repo, AccountsService Service)> Open()
    {
        var ds = new Datasource("sqlite", new SqliteDriver(), new Dictionary<string, string?> { ["DATASOURCE_URL"] = "sqlite:///:memory:" });
        var connection = await ds.CreateConnection();
        await connection.Open();
        await connection.CreateCommand().Execute(Native.N("""
            CREATE TABLE account (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                version INTEGER NOT NULL,
                name TEXT NOT NULL
            )
            """));
        var casing = new ChangeCasingMapper(Casing.Pascal, Casing.Snake);
        var repo = new CRUDRepository<Account>(connection, new CRUDRepositoryOptions<Account>
        {
            Entity = "Account",
            EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["Account"] = "account" }),
            PropertyMappings = casing,
            Ids = ["Id"],
        });
        return (connection, repo, new AccountsService(repo));
    }

    [Fact]
    public async Task SuccessfulUpdateIncrementsVersion()
    {
        var (_, repo, service) = await Open();
        var created = await repo.Create(new Account { Name = "alice", Version = 1 });
        created.Name = "alice-v2";
        var updated = await service.UpdateBy(created);
        var loaded = await repo.ReadSingleById(created.Id);
        Assert.Equal(1, updated.RowsAffected);
        Assert.Equal(2, loaded!.Version);
        Assert.Equal("alice-v2", loaded.Name);
    }

    [Fact]
    public async Task StaleUpdateThrowsAndRowUnchanged()
    {
        var (_, repo, service) = await Open();
        var created = await repo.Create(new Account { Name = "alice", Version = 1 });
        created.Name = "alice-v2";
        await service.UpdateBy(created);
        created.Name = "alice-stale";
        created.Version = 1;
        var error = await Assert.ThrowsAsync<DatasourceException>(() => service.UpdateBy(created));
        var loaded = await repo.ReadSingleById(created.Id);
        Assert.Contains("Update affected 0 rows", error.Message);
        Assert.Equal(2, loaded!.Version);
        Assert.Equal("alice-v2", loaded.Name);
    }

    [Fact]
    public async Task RetryWithCurrentVersionSucceeds()
    {
        var (_, repo, service) = await Open();
        var created = await repo.Create(new Account { Name = "alice", Version = 1 });
        created.Name = "alice-v2";
        await service.UpdateBy(created);
        var current = await repo.ReadSingleById(created.Id);
        current!.Name = "alice-v3";
        var updated = await service.UpdateBy(current);
        var loaded = await repo.ReadSingleById(created.Id);
        Assert.Equal(1, updated.RowsAffected);
        Assert.Equal(3, loaded!.Version);
        Assert.Equal("alice-v3", loaded.Name);
    }

    [Fact]
    public async Task StaleDeleteThrowsThenCurrentDeleteSucceeds()
    {
        var (_, repo, service) = await Open();
        var created = await repo.Create(new Account { Name = "bob", Version = 1 });
        created.Name = "bob-v2";
        await service.UpdateBy(created);
        created.Version = 1;
        var error = await Assert.ThrowsAsync<DatasourceException>(() => service.DeleteBy(created));
        var kept = await repo.ReadSingleById(created.Id);
        Assert.Contains("Delete affected 0 rows", error.Message);
        Assert.Equal(2, kept!.Version);
        var current = await repo.ReadSingleById(created.Id);
        var removed = await service.DeleteBy(current!);
        Assert.Equal(1, removed.RowsAffected);
        Assert.Null(await repo.ReadSingleById(created.Id));
    }

    [Fact]
    public async Task SecondConnectionWithOldVersionThrows()
    {
        var uri = $"sqlite:///file:occ-{Guid.NewGuid():N}?mode=memory&cache=shared";
        var writerDs = new Datasource("sqlite", new SqliteDriver(), new Dictionary<string, string?> { ["DATASOURCE_URL"] = uri });
        var readerDs = new Datasource("sqlite", new SqliteDriver(), new Dictionary<string, string?> { ["DATASOURCE_URL"] = uri });
        var writer = await writerDs.CreateConnection();
        await writer.Open();
        await writer.CreateCommand().Execute(Native.N("""
            CREATE TABLE account (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                version INTEGER NOT NULL,
                name TEXT NOT NULL
            )
            """));
        var reader = await readerDs.CreateConnection();
        await reader.Open();
        var casing = new ChangeCasingMapper(Casing.Pascal, Casing.Snake);
        var options = new CRUDRepositoryOptions<Account>
        {
            Entity = "Account",
            EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["Account"] = "account" }),
            PropertyMappings = casing,
            Ids = ["Id"],
        };
        var writerRepo = new CRUDRepository<Account>(writer, options);
        var readerRepo = new CRUDRepository<Account>(reader, options);
        var writerService = new AccountsService(writerRepo);
        var readerService = new AccountsService(readerRepo);
        var created = await writerRepo.Create(new Account { Name = "carol", Version = 1 });
        var stale = await readerRepo.ReadSingleById(created.Id);
        created.Name = "carol-writer";
        await writerService.UpdateBy(created);
        stale!.Name = "carol-reader";
        var error = await Assert.ThrowsAsync<DatasourceException>(() => readerService.UpdateBy(stale));
        var loaded = await writerRepo.ReadSingleById(created.Id);
        Assert.Contains("Update affected 0 rows", error.Message);
        Assert.Equal("carol-writer", loaded!.Name);
        Assert.Equal(2, loaded.Version);
    }

    [Fact]
    public async Task MissingIdThrows()
    {
        var (_, _, service) = await Open();
        var error = await Assert.ThrowsAsync<DatasourceException>(() =>
            service.UpdateBy(new Account { Id = 999, Name = "missing", Version = 1 }));
        Assert.Contains("Update affected 0 rows", error.Message);
        var deleted = await Assert.ThrowsAsync<DatasourceException>(() =>
            service.DeleteBy(new Account { Id = 999, Version = 1 }));
        Assert.Contains("Delete affected 0 rows", deleted.Message);
    }

    [Fact]
    public async Task BinaryStampDoesNotIncrementAndStaleThrows()
    {
        var ds = new Datasource("sqlite", new SqliteDriver(), new Dictionary<string, string?> { ["DATASOURCE_URL"] = "sqlite:///:memory:" });
        var connection = await ds.CreateConnection();
        await connection.Open();
        await connection.CreateCommand().Execute(Native.N("""
            CREATE TABLE stamp (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                version BLOB NOT NULL,
                name TEXT NOT NULL
            )
            """));
        var casing = new ChangeCasingMapper(Casing.Pascal, Casing.Snake);
        var repo = new CRUDRepository<Stamp>(connection, new CRUDRepositoryOptions<Stamp>
        {
            Entity = "Stamp",
            EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["Stamp"] = "stamp" }),
            PropertyMappings = casing,
            Ids = ["Id"],
        });
        var service = new StampsService(repo);
        var first = new byte[] { 1 };
        var created = await repo.Create(new Stamp { Name = "seal", Version = first });
        created.Name = "seal-v2";
        var updated = await service.UpdateBy(created);
        var loaded = await repo.ReadSingleById(created.Id);
        Assert.Equal(1, updated.RowsAffected);
        Assert.Equal(first, loaded!.Version);
        Assert.Equal("seal-v2", loaded.Name);
        created.Version = [9];
        var error = await Assert.ThrowsAsync<DatasourceException>(() => service.UpdateBy(created));
        Assert.Contains("Update affected 0 rows", error.Message);
        Assert.Equal("seal-v2", (await repo.ReadSingleById(created.Id))!.Name);
    }

    [Fact]
    public async Task RepositoryUpdateWithoutWhereStillWrites()
    {
        var (_, repo, _) = await Open();
        var created = await repo.Create(new Account { Name = "ada", Version = 1 });
        created.Name = "ada-direct";
        created.Version = 9;
        var updated = await repo.Update(created);
        var loaded = await repo.ReadSingleById(created.Id);
        Assert.Equal(1, updated.RowsAffected);
        Assert.Equal(9, loaded!.Version);
        Assert.Equal("ada-direct", loaded.Name);
    }

    [Fact]
    public async Task TwoArgumentUpdateOnInterfaceStillWrites()
    {
        var (_, repo, _) = await Open();
        ICRUDRepository<Account> crud = repo;
        var created = await crud.Create(new Account { Name = "ada", Version = 1 });
        created.Name = "ada-v2";
        var updated = await crud.Update(created, null);
        var loaded = await crud.ReadSingleById(created.Id);
        Assert.Equal(1, updated.RowsAffected);
        Assert.Equal("ada-v2", loaded!.Name);
    }
}
