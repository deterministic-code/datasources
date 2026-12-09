using System.Diagnostics;
using Datasources;
using Datasources.Postgres;
using Npgsql;

namespace Datasources.Postgres.Tests;

public class PostgresReconnectTests
{
    [Fact]
    public async Task ReconnectsAfterTerminate()
    {
        var url = Environment.GetEnvironmentVariable("POSTGRES_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var conn = new PostgresConnection(new PostgresConnectionOptions { Url = url, Schema = isolated.Schema });
            await conn.Open();
            var command = new PostgresCommand(conn);
            var pid = await BackendPid(command);
            await Terminate(url, pid);
            await using var reader = await command.ExecuteReader(Native.N("SELECT 1 AS n"));
            Assert.True(await reader.Next());
            Assert.Equal(new Value.Int(1), reader.Current!["n"]);
            await conn.Close();
        }
        finally
        {
            await isolated.Cleanup();
        }
    }

    [Fact]
    public async Task DoesNotRetryInsideTransaction()
    {
        var url = Environment.GetEnvironmentVariable("POSTGRES_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var conn = new PostgresConnection(new PostgresConnectionOptions { Url = url, Schema = isolated.Schema });
            await conn.Open();
            var command = new PostgresCommand(conn);
            await conn.StartTransaction();
            var pid = await BackendPid(command);
            await Terminate(url, pid);
            await Assert.ThrowsAsync<Exception>(() => command.Execute(Native.N("SELECT 1")));
            await conn.Close();
        }
        finally
        {
            await isolated.Cleanup();
        }
    }

    [Fact]
    public async Task PooledReadsOverlap()
    {
        var url = Environment.GetEnvironmentVariable("POSTGRES_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var conn = new PostgresConnection(new PostgresConnectionOptions { Url = url, Schema = isolated.Schema });
            await conn.Open();
            var started = Stopwatch.StartNew();
            await Task.WhenAll(
                new PostgresCommand(conn).Execute(Native.N("SELECT pg_sleep(1)")),
                new PostgresCommand(conn).Execute(Native.N("SELECT pg_sleep(1)")));
            Assert.True(started.ElapsedMilliseconds < 1500, $"reads serialized: {started.Elapsed}");
            await conn.Close();
        }
        finally
        {
            await isolated.Cleanup();
        }
    }

    [Fact]
    public async Task TransactionIsNotVisibleOnAnotherConnection()
    {
        var url = Environment.GetEnvironmentVariable("POSTGRES_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var writer = new PostgresConnection(new PostgresConnectionOptions { Url = url, Schema = isolated.Schema });
            var reader = new PostgresConnection(new PostgresConnectionOptions { Url = url, Schema = isolated.Schema });
            await writer.Open();
            await reader.Open();
            var write = new PostgresCommand(writer);
            var read = new PostgresCommand(reader);
            await write.Execute(Native.N("CREATE TABLE t (id SERIAL PRIMARY KEY, name TEXT)"));
            var txn = await writer.StartTransaction();
            await write.Execute(Native.N("INSERT INTO t (name) VALUES ('hidden')"));
            Assert.Equal(1, await Count(write));
            Assert.Equal(0, await Count(read));
            await txn.Commit();
            Assert.Equal(1, await Count(read));
            await writer.Close();
            await reader.Close();
        }
        finally
        {
            await isolated.Cleanup();
        }
    }

    static async Task<long> Count(PostgresCommand command)
    {
        await using var reader = await command.ExecuteReader(Native.N("SELECT COUNT(*) AS n FROM t"));
        Assert.True(await reader.Next());
        return reader.Current!["n"] is Value.Int n ? n.Item : throw new InvalidOperationException();
    }

    static async Task<int> BackendPid(PostgresCommand command)
    {
        await using var reader = await command.ExecuteReader(Native.N("SELECT pg_backend_pid() AS id"));
        Assert.True(await reader.Next());
        return reader.Current!["id"] switch
        {
            Value.Int n => (int)n.Item,
            _ => throw new InvalidOperationException()
        };
    }

    static async Task Terminate(string url, int pid)
    {
        await using var killer = new NpgsqlConnection(PostgresConnectionString.ToConnectionString(url));
        await killer.OpenAsync();
        await using var command = killer.CreateCommand();
        command.CommandText = $"SELECT pg_terminate_backend({pid})";
        await command.ExecuteNonQueryAsync();
    }

    static async Task<(string Schema, Func<Task> Cleanup)> Isolate(string url)
    {
        var schema = $"ds_{Guid.NewGuid():N}"[..18];
        await using (var admin = new NpgsqlConnection(PostgresConnectionString.ToConnectionString(url)))
        {
            await admin.OpenAsync();
            await using var create = admin.CreateCommand();
            create.CommandText = $"CREATE SCHEMA {schema}";
            await create.ExecuteNonQueryAsync();
        }
        return (schema, async () =>
        {
            await using var drop = new NpgsqlConnection(PostgresConnectionString.ToConnectionString(url));
            await drop.OpenAsync();
            await using var cmd = drop.CreateCommand();
            cmd.CommandText = $"DROP SCHEMA {schema} CASCADE";
            await cmd.ExecuteNonQueryAsync();
        });
    }
}
