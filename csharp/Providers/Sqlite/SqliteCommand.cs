using System.Data.Common;
using System.Text.RegularExpressions;
using Datasources;
using SqliteCmd = global::Microsoft.Data.Sqlite.SqliteCommand;

namespace Datasources.Sqlite;

internal sealed class SqliteCommand : CommandMiddlewareHost, ICommand
{
    const int CacheLimit = 256;
    static readonly object Gate = new();
    static readonly Dictionary<string, (string Text, string[] Names)> Positional = [];
    static readonly Queue<string> PositionalOrder = [];
    static readonly Regex Named = new(@"\$([A-Za-z_][A-Za-z0-9_]*)", RegexOptions.Compiled);

    readonly StatementTextRenderer statements;
    SqliteCmd? prepared;
    string? preparedText;

    public SqliteCommand(SqliteConnection connection, StatementTextRenderer? statements = null)
    {
        Connection = connection;
        this.statements = statements ?? new StatementTextRenderer(t => new SqliteStatementRenderer(t));
    }
    public IConnection Connection { get; }
    SqliteConnection Typed => (SqliteConnection)Connection;

    public Task<IReader<Row>> ExecuteReader(Native text, IReadOnlyList<Parameter>? parameters = null) =>
        Run(text.Text, parameters, async (query, paramsList) =>
        {
            if (string.IsNullOrWhiteSpace(query))
                return ((IReader<Row>)new ArrayReader<Row>([]), (IReadOnlyList<Row>)[]);
            Typed.EnsureOpen();
            var parts = SplitStatements.Split(query);
            if (parts.Count == 0)
                return ((IReader<Row>)new ArrayReader<Row>([]), (IReadOnlyList<Row>)[]);
            var bound = Helpers.ParametersToRecord(paramsList);
            var index = 0;
            var current = Open(parts[0], bound, Schema);
            return await FirstResultReader.Capture(new StreamingReader(
                async () => await current.Next() ? current.Current : null,
                async () =>
                {
                    await current.DisposeAsync();
                    index++;
                    if (index >= parts.Count) return false;
                    current = Open(parts[index], bound, Schema);
                    return true;
                },
                async () => await current.DisposeAsync()));
        });

    public Task<IReader<Row>> ExecuteReader(IStatement statement, IReadOnlyList<Parameter>? parameters = null) =>
        ExecuteReader(new Native(statements.Render(statement)), parameters);

    public Task<Response> Execute(IStatement statement, IReadOnlyList<Parameter>? parameters = null) =>
        statement switch
        {
            IReturnStatement or ISelectStatement => FirstCell(statement, parameters),
            RebuildTableStatement rebuild => ExecuteRebuild(rebuild, parameters),
            _ => Execute(new Native(statements.Render(statement)), parameters)
        };

    public Task<Response> Execute(Native text, IReadOnlyList<Parameter>? parameters = null) =>
        Run(text.Text, parameters, async (query, paramsList) =>
        {
            if (string.IsNullOrWhiteSpace(query))
                return (new Response(Value.Null.Instance, 0, paramsList), (IReadOnlyList<Row>)[]);
            Typed.EnsureOpen();
            var executed = RunSql(query, paramsList);
            return (new Response(executed.Result, executed.RowsAffected, executed.Parameters), (IReadOnlyList<Row>)[]);
        });

    Task<Response> ExecuteRebuild(RebuildTableStatement statement, IReadOnlyList<Parameter>? parameters) =>
        Run(statements.Render(statement), parameters, async (query, paramsList) =>
        {
            if (string.IsNullOrWhiteSpace(query))
                return (new Response(Value.Null.Instance, 0, paramsList), (IReadOnlyList<Row>)[]);
            Typed.EnsureOpen();
            await Typed.Gate.WaitAsync();
            try
            {
                var previous = Scalar("PRAGMA foreign_keys");
                Exec("PRAGMA foreign_keys = OFF");
                Exec("BEGIN");
                try
                {
                    var executed = ExecuteParts(query, paramsList);
                    if (!ForeignKeysOk() || !IntegrityOk())
                        throw new InvalidOperationException("RebuildTableStatement failed integrity checks");
                    Exec("COMMIT");
                    return (new Response(executed.Result, executed.RowsAffected, executed.Parameters), (IReadOnlyList<Row>)[]);
                }
                catch
                {
                    try { Exec("ROLLBACK"); } catch { /* keep the original failure */ }
                    throw;
                }
                finally
                {
                    Exec(previous is "0" ? "PRAGMA foreign_keys = OFF" : "PRAGMA foreign_keys = ON");
                }
            }
            finally
            {
                Typed.Gate.Release();
            }
        });

    SqliteExecuteResult RunSql(string sql, IReadOnlyList<Parameter>? parameters)
    {
        Typed.Gate.Wait();
        try
        {
            return ExecuteParts(sql, parameters);
        }
        finally
        {
            Typed.Gate.Release();
        }
    }

    SqliteExecuteResult ExecuteParts(string sql, IReadOnlyList<Parameter>? parameters)
    {
        var rows = 0;
        Value result = Value.Null.Instance;
        var named = Helpers.ParametersToRecord(parameters);
        foreach (var part in SplitStatements.Split(sql))
        {
            var command = BindPrepared(part, named);
            using var reader = command.ExecuteReader();
            do
            {
                if (reader.FieldCount > 0 && reader.Read())
                    result = Value.From(reader.IsDBNull(0) ? null : reader.GetValue(0));
            } while (reader.NextResult());
            rows += Math.Max(reader.RecordsAffected, 0);
        }
        return new SqliteExecuteResult(rows, result, parameters);
    }

    void Exec(string sql)
    {
        using var command = Typed.Require().CreateCommand();
        command.CommandText = sql;
        command.ExecuteNonQuery();
    }

    string Scalar(string sql)
    {
        using var command = Typed.Require().CreateCommand();
        command.CommandText = sql;
        var value = command.ExecuteScalar();
        return value?.ToString() ?? "0";
    }

    bool ForeignKeysOk()
    {
        using var command = Typed.Require().CreateCommand();
        command.CommandText = "PRAGMA foreign_key_check";
        using var reader = command.ExecuteReader();
        return !reader.Read();
    }

    bool IntegrityOk()
    {
        using var command = Typed.Require().CreateCommand();
        command.CommandText = "PRAGMA integrity_check";
        var value = command.ExecuteScalar();
        return string.Equals(value?.ToString(), "ok", StringComparison.OrdinalIgnoreCase);
    }

    IReader<Row> Open(string sql, Row parameters, Schema? schema = null)
    {
        var command = BindPositional(sql, parameters);
        try
        {
            var reader = command.ExecuteReader();
            string[]? names = null;
            return new StreamingReader(
                () =>
                {
                    if (!reader.Read()) return Task.FromResult<Row?>(null);
                    names ??= Columns(reader);
                    var row = new Row();
                    for (var i = 0; i < reader.FieldCount; i++)
                    {
                        var cell = Value.From(reader.IsDBNull(i) ? null : reader.GetValue(i));
                        row[names[i]] = Converted(schema, names[i], cell);
                    }
                    return Task.FromResult<Row?>(row);
                },
                () =>
                {
                    names = null;
                    return Task.FromResult(reader.NextResult());
                },
                () =>
                {
                    reader.Dispose();
                    command.Dispose();
                    return Task.CompletedTask;
                });
        }
        catch
        {
            command.Dispose();
            throw;
        }
    }

    static string[] Columns(global::Microsoft.Data.Sqlite.SqliteDataReader reader)
    {
        var names = new string[reader.FieldCount];
        for (var i = 0; i < names.Length; i++)
            names[i] = reader.GetName(i);
        var duplicated = names.GroupBy(name => name).Where(group => group.Count() > 1).Select(group => group.Key).ToHashSet();
        if (duplicated.Count == 0) return names;
        var schema = reader.GetColumnSchema();
        for (var i = 0; i < names.Length; i++)
        {
            if (!duplicated.Contains(names[i])) continue;
            var baseTable = schema[i].BaseTableName;
            var column = schema[i].BaseColumnName;
            if (!string.IsNullOrEmpty(baseTable) && !string.IsNullOrEmpty(column))
                names[i] = $"{baseTable}.{column}";
        }
        return names;
    }

    static Value Converted(Schema? schema, string name, Value cell)
    {
        if (schema?.Types.TryGetValue(name, out var spec) != true || spec is null) return cell;
        var src = cell.ToObject()?.GetType();
        if (src is null) return cell;
        var dest = RowTypeConverter.DestinationType(spec);
        return SqliteRowTypeConverters.All.TryGetValue((src, dest), out var converter)
            ? converter.Convert(cell)
            : cell;
    }

    SqliteCmd Bind(string sql, Row parameters)
    {
        var command = Typed.Require().CreateCommand();
        command.CommandText = sql;
        foreach (var (name, value) in parameters)
        {
            var key = name[0] is '$' or '@' or ':' ? name : $"${name}";
            command.Parameters.AddWithValue(key, SqliteRowTypeConverters.Reverse(value).ToObject() ?? DBNull.Value);
        }
        return command;
    }

    static (string Text, string[] Names) RewritePositional(string sql)
    {
        lock (Gate)
        {
            if (Positional.TryGetValue(sql, out var hit)) return hit;
        }
        var names = new List<string>();
        var text = Named.Replace(sql, match =>
        {
            names.Add(match.Groups[1].Value);
            return $"$p{names.Count - 1}";
        });
        var layout = (text, names.ToArray());
        lock (Gate)
        {
            if (Positional.TryGetValue(sql, out var hit)) return hit;
            Positional[sql] = layout;
            PositionalOrder.Enqueue(sql);
            if (PositionalOrder.Count > CacheLimit) Positional.Remove(PositionalOrder.Dequeue());
        }
        return layout;
    }

    SqliteCmd BindPositional(string sql, Row parameters)
    {
        var (text, names) = RewritePositional(sql);
        var command = Typed.Require().CreateCommand();
        command.CommandText = text;
        BindValues(command, names, parameters);
        return command;
    }

    SqliteCmd BindPrepared(string sql, Row parameters)
    {
        var (text, names) = RewritePositional(sql);
        if (prepared is { } cached && preparedText == text)
        {
            BindValues(cached, names, parameters);
            return cached;
        }
        prepared?.Dispose();
        var command = Typed.Require().CreateCommand();
        command.CommandText = text;
        BindValues(command, names, parameters);
        prepared = command;
        preparedText = text;
        return command;
    }

    static void BindValues(SqliteCmd command, string[] names, Row parameters)
    {
        if (command.Parameters.Count == names.Length)
        {
            for (var index = 0; index < names.Length; index++)
                command.Parameters[index].Value = Cell(parameters, names[index]);
            return;
        }
        command.Parameters.Clear();
        for (var index = 0; index < names.Length; index++)
            command.Parameters.AddWithValue($"$p{index}", Cell(parameters, names[index]));
    }

    static object Cell(Row parameters, string name) =>
        parameters.TryGetValue(name, out var value)
            ? SqliteRowTypeConverters.Reverse(value).ToObject() ?? DBNull.Value
            : DBNull.Value;

    sealed record SqliteExecuteResult(
        int RowsAffected,
        Value Result,
        IReadOnlyList<Parameter>? Parameters = null);
}
