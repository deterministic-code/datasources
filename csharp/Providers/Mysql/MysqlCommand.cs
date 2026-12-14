using System.Data;
using MySqlConnector;
using DataDirection = System.Data.ParameterDirection;

namespace Datasources.Mysql;

internal sealed class MysqlCommand : CommandMiddlewareHost, ICommand
{
    readonly StatementTextRenderer statements;

    public MysqlCommand(MysqlConnection connection, StatementTextRenderer? statements = null)
    {
        Connection = connection;
        this.statements = statements ?? MysqlDriver.Statements;
    }
    public IConnection Connection { get; }
    MysqlConnection Typed => (MysqlConnection)Connection;

    public Task<IReader<Row>> ExecuteReader(Native text, IReadOnlyList<Parameter>? parameters = null) =>
        Run(text.Text, parameters, async (query, paramsList) =>
        {
            if (string.IsNullOrWhiteSpace(query))
                return ((IReader<Row>)new ArrayReader<Row>([]), (IReadOnlyList<Row>)[]);
            var parts = SplitStatements.Split(query);
            if (parts.Count == 0)
                return ((IReader<Row>)new ArrayReader<Row>([]), (IReadOnlyList<Row>)[]);
            var reader = await Open(parts, Helpers.ParametersToRecord(paramsList));
            return await FirstResultReader.Capture(reader);
        });

    public Task<Response> Execute(Native text, IReadOnlyList<Parameter>? parameters = null) =>
        Run(text.Text, parameters, async (query, paramsList) =>
        {
            if (string.IsNullOrWhiteSpace(query))
                return (new Response(Value.Null.Instance, 0, paramsList), (IReadOnlyList<Row>)[]);
            var result = await RunSql(query, paramsList);
            return (new Response(result.Result, result.RowsAffected, result.Parameters), (IReadOnlyList<Row>)[]);
        });

    public Task<IReader<Row>> ExecuteReader(IStatement statement, IReadOnlyList<Parameter>? parameters = null) =>
        ExecuteReader(new Native(statements.Render(statement)), parameters);

    public Task<Response> Execute(IStatement statement, IReadOnlyList<Parameter>? parameters = null) =>
        statement switch
        {
            IReturnStatement or ISelectStatement => FirstCell(statement, parameters),
            ExecuteStoredProcedureStatement { Name: { } name } when HasOutput(parameters) =>
                ExecuteProcedure(name, parameters),
            _ => Execute(new Native(statements.Render(statement)), parameters)
        };

    Task<Response> ExecuteProcedure(string name, IReadOnlyList<Parameter>? parameters) =>
        Run(name, parameters, async (_, list) =>
            await Typed.WithSession(async db =>
            {
                using var command = Bind(db, name, list, procedure: true);
                var rows = await command.ExecuteNonQueryAsync();
                return (new Response(Value.Null.Instance, Math.Max(rows, 0), Applied(command, list)), (IReadOnlyList<Row>)[]);
            }));

    Task<MysqlExecuteResult> RunSql(string sql, IReadOnlyList<Parameter>? parameters) =>
        Typed.WithSession(async db =>
        {
            var rows = 0;
            Value result = Value.Null.Instance;
            IReadOnlyList<Parameter>? applied = parameters;
            foreach (var part in SplitStatements.Split(sql))
            {
                var names = SplitStatements.Parameters(part).ToHashSet();
                var used = parameters is null
                    ? null
                    : parameters.Where(parameter => names.Contains(parameter.Name.TrimStart('$', '@', ':'))).ToArray();
                using var command = Bind(db, part, used);
                await using var reader = await command.ExecuteReaderAsync();
                do
                {
                    if (reader.FieldCount > 0 && await reader.ReadAsync())
                        result = Value.From(reader.IsDBNull(0) ? null : reader.GetValue(0));
                } while (await reader.NextResultAsync());
                rows += Math.Max(reader.RecordsAffected, 0);
                applied = Applied(command, parameters);
            }
            return new MysqlExecuteResult(rows, result, applied);
        });

    async Task<StreamingReader> Open(IReadOnlyList<string> parts, Row parameters)
    {
        var db = await Typed.Checkout();
        try
        {
            return await OpenParts(db, parts, parameters);
        }
        catch (Exception e) when (Typed.CanRetry(e))
        {
            await Typed.Release(db);
            db = await Typed.Checkout();
            try
            {
                return await OpenParts(db, parts, parameters);
            }
            catch
            {
                await Typed.Release(db);
                throw;
            }
        }
        catch
        {
            await Typed.Release(db);
            throw;
        }
    }

    async Task<StreamingReader> OpenParts(MySqlConnection db, IReadOnlyList<string> parts, Row parameters)
    {
        var index = 0;
        Live? current = null;
        try
        {
            current = await OpenOn(db, parts[index], parameters);
            while (!current.HasFields && index + 1 < parts.Count)
            {
                await current.Reader.DisposeAsync();
                index++;
                current = await OpenOn(db, parts[index], parameters);
            }
            return new StreamingReader(
                async () => await current.Reader.Next() ? current.Reader.Current : null,
                async () =>
                {
                    if (await current.Reader.NextResult())
                        return true;
                    while (index + 1 < parts.Count)
                    {
                        await current.Reader.DisposeAsync();
                        index++;
                        current = await OpenOn(db, parts[index], parameters);
                        if (current.HasFields)
                            return true;
                    }
                    return false;
                },
                async () =>
                {
                    await current.Reader.DisposeAsync();
                    await Typed.Release(db);
                });
        }
        catch
        {
            if (current is not null)
                await current.Reader.DisposeAsync();
            throw;
        }
    }

    async Task<Live> OpenOn(MySqlConnection db, string sql, Row parameters)
    {
        var command = Bind(db, sql, Used(parameters, sql));
        try
        {
            var reader = await command.ExecuteReaderAsync();
            async Task<bool> NextSet()
            {
                while (await reader.NextResultAsync())
                    if (reader.FieldCount > 0)
                        return true;
                return false;
            }
            async Task Dispose()
            {
                await reader.DisposeAsync();
                await command.DisposeAsync();
            }
            if (reader.FieldCount == 0 && !await NextSet())
                return new Live(
                    new StreamingReader(
                        () => Task.FromResult<Row?>(null),
                        () => Task.FromResult(false),
                        Dispose),
                    false);
            return new Live(
                new StreamingReader(
                    async () =>
                    {
                        if (!await reader.ReadAsync()) return null;
                        var row = new Row();
                        for (var i = 0; i < reader.FieldCount; i++)
                            row[reader.GetName(i)] = Value.From(reader.IsDBNull(i) ? null : reader.GetValue(i));
                        return row;
                    },
                    NextSet,
                    Dispose),
                true);
        }
        catch
        {
            await command.DisposeAsync();
            throw;
        }
    }

    static Row Used(Row parameters, string sql)
    {
        var names = SplitStatements.Parameters(sql).ToHashSet();
        var used = new Row();
        foreach (var (name, value) in parameters)
            if (names.Contains(name.TrimStart('$', '@', ':')))
                used[name] = value;
        return used;
    }

    sealed record Live(StreamingReader Reader, bool HasFields);

    MySqlCommand Bind(MySqlConnection db, string sql, IReadOnlyList<Parameter>? parameters, bool procedure = false)
    {
        var command = db.CreateCommand();
        var list = parameters ?? [];
        if (procedure)
        {
            command.CommandType = CommandType.StoredProcedure;
            command.CommandText = sql;
        }
        else
            command.CommandText = MysqlDriver.Placeholders(sql);
        foreach (var parameter in list)
        {
            var key = parameter.Name.TrimStart('$', '@', ':');
            var name = $"@{key}";
            if (command.Parameters.Contains(name)) continue;
            var native = command.Parameters.AddWithValue(name, MysqlRowTypeConverters.Reverse(parameter.Value).ToObject() ?? DBNull.Value);
            native.Direction = Native(parameter.Direction);
        }
        return command;
    }

    MySqlCommand Bind(MySqlConnection db, string sql, Row parameters)
    {
        var command = db.CreateCommand();
        command.CommandText = MysqlDriver.Placeholders(sql);
        foreach (var (name, value) in parameters)
        {
            var key = name[0] is '@' or ':' or '$' ? name.TrimStart('$', '@', ':') : name;
            var parameter = $"@{key}";
            if (command.Parameters.Contains(parameter)) continue;
            command.Parameters.AddWithValue(parameter, MysqlRowTypeConverters.Reverse(value).ToObject() ?? DBNull.Value);
        }
        return command;
    }

    static bool HasOutput(IReadOnlyList<Parameter>? parameters) =>
        parameters?.Any(parameter => parameter.Direction != Datasources.ParameterDirection.Input) == true;

    static IReadOnlyList<Parameter>? Applied(MySqlCommand command, IReadOnlyList<Parameter>? parameters) =>
        parameters is null ? null
        : [.. parameters.Select(p => p.Direction == Datasources.ParameterDirection.Input
            ? p
            : p with { Value = Value.From(command.Parameters[$"@{p.Name.TrimStart('$', '@', ':')}"].Value) })];

    static DataDirection Native(Datasources.ParameterDirection direction) => direction switch
    {
        Datasources.ParameterDirection.Output => DataDirection.Output,
        Datasources.ParameterDirection.InputOutput => DataDirection.InputOutput,
        Datasources.ParameterDirection.ReturnValue => DataDirection.ReturnValue,
        _ => DataDirection.Input
    };
}
