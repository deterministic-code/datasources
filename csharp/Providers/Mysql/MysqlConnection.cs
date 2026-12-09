using System.Net.Sockets;
using MySqlConnector;

namespace Datasources.Mysql;

internal sealed class MysqlConnection : IConnection
{
    const string AnsiQuotes = "SET SESSION sql_mode = CONCAT(@@sql_mode, ',ANSI_QUOTES')";
    MySqlConnection? _pinned;

    public string Url { get; }
    public string Provider => "mysql";
    public ICommand CreateCommand() =>
        new MysqlCommand(this, new StatementTextRenderer(t => new MysqlStatementRenderer(t)));
    public bool IsOpen { get; private set; }

    public MysqlConnection(IReadOnlyDictionary<string, string?>? options)
        : this(new MysqlConnectionOptions
        {
            Url = DatasourceOptions.Value(options, "DATASOURCE_URL")
        })
    {
    }

    public MysqlConnection(MysqlConnectionOptions? options = null)
    {
        options ??= new MysqlConnectionOptions();
        Url = options.Url ?? "";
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
            await ExecOn(db, $"SET TRANSACTION ISOLATION LEVEL {IsolationSql.Of(isolation)}");
            await ExecOn(db, "START TRANSACTION");
        }
        catch
        {
            _pinned = null;
            await db.DisposeAsync();
            throw;
        }
        return new MysqlTransaction(this, isolation);
    }

    public void EnsureOpen()
    {
        if (!IsOpen) throw new DatasourceException("Connection is not open");
    }

    internal bool CanRetry(Exception error) => _pinned is null && IsClosedOrIo(error);

    internal async Task<MySqlConnection> Checkout()
    {
        EnsureOpen();
        return _pinned ?? await Connect();
    }

    internal async Task Release(MySqlConnection db)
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

    internal async Task<T> WithSession<T>(Func<MySqlConnection, Task<T>> work)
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

    async Task<MySqlConnection> Connect()
    {
        var db = new MySqlConnection(MysqlConnectionString.ToConnectionString(Url));
        await db.OpenAsync();
        try
        {
            await ExecOn(db, AnsiQuotes);
            return db;
        }
        catch
        {
            await db.DisposeAsync();
            throw;
        }
    }

    static async Task ExecOn(MySqlConnection db, string sql)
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
            if (current is MySqlException mysql && mysql.Number is 1927 or 2006 or 2013 or 4031)
                return true;
        }
        return false;
    }
}
