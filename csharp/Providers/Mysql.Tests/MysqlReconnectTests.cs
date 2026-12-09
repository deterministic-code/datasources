using System.Diagnostics;
using Datasources;
using Datasources.Mysql;
using MySqlConnector;

namespace Datasources.Mysql.Tests;

public class MysqlReconnectTests
{
    [Fact]
    public async Task ReconnectsAfterKill()
    {
        var url = Environment.GetEnvironmentVariable("MYSQL_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var conn = new MysqlConnection(new MysqlConnectionOptions { Url = isolated.Url });
            await conn.Open();
            var command = new MysqlCommand(conn);
            var id = await SessionId(command);
            await Kill(isolated.Url, id);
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
        var url = Environment.GetEnvironmentVariable("MYSQL_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var conn = new MysqlConnection(new MysqlConnectionOptions { Url = isolated.Url });
            await conn.Open();
            var command = new MysqlCommand(conn);
            await conn.StartTransaction();
            var id = await SessionId(command);
            await Kill(isolated.Url, id);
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
        var url = Environment.GetEnvironmentVariable("MYSQL_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var conn = new MysqlConnection(new MysqlConnectionOptions { Url = isolated.Url });
            await conn.Open();
            var started = Stopwatch.StartNew();
            await Task.WhenAll(
                new MysqlCommand(conn).Execute(Native.N("SELECT SLEEP(1)")),
                new MysqlCommand(conn).Execute(Native.N("SELECT SLEEP(1)")));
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
        var url = Environment.GetEnvironmentVariable("MYSQL_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var writer = new MysqlConnection(new MysqlConnectionOptions { Url = isolated.Url });
            var reader = new MysqlConnection(new MysqlConnectionOptions { Url = isolated.Url });
            await writer.Open();
            await reader.Open();
            var write = new MysqlCommand(writer);
            var read = new MysqlCommand(reader);
            await write.Execute(Native.N("CREATE TABLE t (id INTEGER PRIMARY KEY AUTO_INCREMENT, name TEXT)"));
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

    static async Task<long> Count(MysqlCommand command)
    {
        await using var reader = await command.ExecuteReader(Native.N("SELECT COUNT(*) AS n FROM t"));
        Assert.True(await reader.Next());
        return reader.Current!["n"] is Value.Int n ? n.Item : throw new InvalidOperationException();
    }

    static async Task<long> SessionId(MysqlCommand command)
    {
        await using var reader = await command.ExecuteReader(Native.N("SELECT CONNECTION_ID() AS id"));
        Assert.True(await reader.Next());
        return reader.Current!["id"] switch
        {
            Value.Int n => n.Item,
            Value.Text text => long.Parse(text.Item),
            _ => throw new InvalidOperationException()
        };
    }

    static async Task Kill(string url, long id)
    {
        await using var killer = new MySqlConnection(MysqlConnectionString.ToConnectionString(url));
        await killer.OpenAsync();
        await using var command = killer.CreateCommand();
        command.CommandText = $"KILL CONNECTION {id}";
        await command.ExecuteNonQueryAsync();
    }

    static async Task<(string Url, Func<Task> Cleanup)> Isolate(string baseUrl)
    {
        var name = $"ds_{Guid.NewGuid():N}"[..18];
        await using (var admin = new MySqlConnection(MysqlConnectionString.ToConnectionString(baseUrl)))
        {
            await admin.OpenAsync();
            await using var create = admin.CreateCommand();
            create.CommandText = $"CREATE DATABASE `{name}`";
            await create.ExecuteNonQueryAsync();
        }
        var isolated = ReplaceDatabase(baseUrl, name);
        return (isolated, async () =>
        {
            await using var drop = new MySqlConnection(MysqlConnectionString.ToConnectionString(baseUrl));
            await drop.OpenAsync();
            await using var cmd = drop.CreateCommand();
            cmd.CommandText = $"DROP DATABASE `{name}`";
            await cmd.ExecuteNonQueryAsync();
        });
    }

    static string ReplaceDatabase(string url, string name)
    {
        if (!url.StartsWith("mysql://", StringComparison.OrdinalIgnoreCase))
            return $"{url};Database={name}";
        var uri = new Uri(url);
        var builder = new UriBuilder(uri) { Path = name };
        return builder.Uri.ToString();
    }
}
