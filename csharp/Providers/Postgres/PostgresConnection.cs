using System.Net.Sockets;
using Npgsql;

namespace Datasources.Postgres;

internal sealed class PostgresConnection : IConnection
{
    NpgsqlConnection? _pinned;

    public string Url { get; }
    public string? Schema { get; }
    public string Provider => "postgres";
    public ICommand CreateCommand() =>
        new PostgresCommand(this, new StatementTextRenderer(t => new PostgresStatementRenderer(t)));
    public bool IsOpen { get; private set; }

    public PostgresConnection(IReadOnlyDictionary<string, string?>? options)
        : this(Options(options))
    {
    }

    static PostgresConnectionOptions Options(IReadOnlyDictionary<string, string?>? options)
    {
        var url = DatasourceOptions.Value(options, "DATASOURCE_URL");
        return new PostgresConnectionOptions
        {
            Url = url,
            Schema = DatasourceUrlParser.Parse(url)?.Schema
        };
    }

    public PostgresConnection(PostgresConnectionOptions? options = null)
    {
        options ??= new PostgresConnectionOptions();
        Url = options.Url ?? "";
        Schema = options.Schema;
    }

    public async Task Open()
    {
        if (IsOpen) throw new DatasourceException("Connection is already open");
        await using (await Connect()) { }
        IsOpen = true;
    }

    public async Task Close()
    {
        if (_pinned is not null)
        {
            await _pinned.DisposeAsync();
            _pinned = null;
        }
        IsOpen = false;
    }

    public async Task<ITransaction> StartTransaction(IsolationLevel isolation = IsolationLevel.ReadCommitted)
    {
        EnsureOpen();
        var db = await Connect();
        _pinned = db;
        try
        {
            await ExecOn(db, $"BEGIN ISOLATION LEVEL {PostgresBind.IsolationSql(isolation)}");
        }
        catch
        {
            _pinned = null;
            await db.DisposeAsync();
            throw;
        }
        return new PostgresTransaction(this, isolation);
    }

    public void EnsureOpen()
    {
        if (!IsOpen) throw new DatasourceException("Connection is not open");
    }

    internal bool CanRetry(Exception error) => _pinned is null && IsClosedOrIo(error);

    internal async Task<NpgsqlConnection> Checkout()
    {
        EnsureOpen();
        return _pinned ?? await Connect();
    }

    internal async Task Release(NpgsqlConnection db)
    {
        if (ReferenceEquals(db, _pinned)) return;
        await db.DisposeAsync();
    }

    internal async Task Finish(string sql)
    {
        var db = _pinned ?? throw new DatasourceException("Connection is not open");
        try
        {
            await ExecOn(db, sql);
        }
        finally
        {
            _pinned = null;
            await db.DisposeAsync();
        }
    }

    internal async Task<T> WithSession<T>(Func<NpgsqlConnection, Task<T>> work)
    {
        EnsureOpen();
        Exception? retry = null;
        for (var attempt = 0; attempt < 2; attempt++)
        {
            var db = await Checkout();
            try
            {
                return await work(db);
            }
            catch (Exception e) when (attempt == 0 && CanRetry(e))
            {
                retry = e;
            }
            finally
            {
                await Release(db);
            }
        }
        throw retry!;
    }

    async Task<NpgsqlConnection> Connect()
    {
        var db = new NpgsqlConnection(PostgresConnectionString.ToConnectionString(Url));
        await db.OpenAsync();
        try
        {
            if (!string.IsNullOrEmpty(Schema))
                await ExecOn(db, $"SET search_path TO {Schema}");
            return db;
        }
        catch
        {
            await db.DisposeAsync();
            throw;
        }
    }

    static async Task ExecOn(NpgsqlConnection db, string sql)
    {
        using var command = db.CreateCommand();
        command.CommandText = sql;
        await command.ExecuteNonQueryAsync();
    }

    static bool IsClosedOrIo(Exception error)
    {
        for (var current = error; current is not null; current = current.InnerException)
        {
            if (current is IOException or SocketException or ObjectDisposedException)
                return true;
            if (current is PostgresException postgres && postgres.SqlState is "57P01" or "57P02" or "57P03" or "08006" or "08003" or "08001")
                return true;
            if (current is NpgsqlException npgsql && npgsql.IsTransient)
                return true;
        }
        return false;
    }
}
