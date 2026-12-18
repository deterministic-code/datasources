using Datasources;

namespace Datasources.Mysql;

internal sealed class MysqlStoredProcedureStatementRenderer
{
    static string TypeOf(RoutineParameter parameter) => MysqlDriver.NativeType(parameter);

    static string Params(IReadOnlyList<RoutineParameter> list) =>
        string.Join(",\n", list.Select(parameter => $"  IN {parameter.Name} {TypeOf(parameter)}"));

    static string Where(IReadOnlyList<string> columns) =>
        string.Join(" AND ", columns.Select(column => $"t.{column} = {column}"));

    static bool Binary(RoutineParameter parameter) =>
        parameter.Type.Equals("binary", StringComparison.OrdinalIgnoreCase);

    static string JsonType(RoutineParameter parameter) =>
        Binary(parameter) ? "TEXT"
        : MysqlDriver.ColumnTypes.TryGetValue(parameter.Type, out var sql) ? sql
        : parameter.Type;

    static string Quote(string name) => MysqlDriver.Quote(name);

    static string Qualified(string alias, string name) => $"{alias}.{Quote(name)}";

    static IReadOnlyList<string> MatchOf(IReadOnlyList<string>? match, string key) =>
        match is { Count: > 0 } keys ? keys : [key];

    static string JsonColumns(IReadOnlyList<RoutineParameter> columns) =>
        string.Join(", ", columns.Select(column => $"{Quote(column.Name)} {JsonType(column)} PATH '$.{column.Name}'"));

    static string InsertColumns(IReadOnlyList<RoutineParameter> columns) =>
        string.Join(", ", columns.Select(column => Quote(column.Name)));

    static string SelectList(IReadOnlyList<RoutineParameter> columns) =>
        string.Join(", ", columns.Select(column => Binary(column) ? $"FROM_BASE64({Quote(column.Name)})" : Quote(column.Name)));

    static string Assign(RoutineParameter column, string alias) =>
        Binary(column)
            ? $"{Qualified("c", column.Name)} = FROM_BASE64({Qualified(alias, column.Name)})"
            : $"{Qualified("c", column.Name)} = {Qualified(alias, column.Name)}";

    static bool Text(RoutineParameter? parameter) =>
        parameter?.Type.Equals("string", StringComparison.OrdinalIgnoreCase) == true;

    static string Equal(RoutineParameter? column, string name)
    {
        var left = Qualified("c", name);
        var right = Qualified("payload_rows", name);
        return Text(column)
            ? $"{left} COLLATE utf8mb4_0900_ai_ci = {right} COLLATE utf8mb4_0900_ai_ci"
            : $"{left} = {right}";
    }

    static RoutineParameter Column(CreateBulkDeleteStoredProcedureStatement statement, string name) =>
        statement.Columns.FirstOrDefault(column => column.Name == name)
        ?? throw new InvalidOperationException($"{statement.Name}: missing key column \"{name}\"");

    static string Procedure(string name, string signature, string body) =>
        $"""
        DROP PROCEDURE IF EXISTS {name};
        GO
        CREATE PROCEDURE {name}({signature})
        BEGIN
        {body}
        END;
        """;

    public string Render(CreateCreateStoredProcedureStatement statement)
    {
        var generated = statement.GeneratedKey;
        var insertCols = generated
            ? string.Join(", ", statement.Columns)
            : string.Join(", ", statement.Parameters.Select(parameter => parameter.Name));
        var vals = generated
            ? string.Join(", ", statement.Columns.Select(column => column == statement.Key ? "new_id" : column))
            : string.Join(", ", statement.Parameters.Select(parameter => parameter.Name));
        var body = generated
            ? $"""
              DECLARE new_id VARCHAR(36);
              SET new_id = UUID();
              INSERT INTO {MysqlDriver.Quote(statement.Table)} ({insertCols})
              VALUES ({vals});
              SELECT new_id AS {statement.Key};
            """
            : $"""
              INSERT INTO {MysqlDriver.Quote(statement.Table)} ({insertCols})
              VALUES ({vals});
              SELECT LAST_INSERT_ID() AS {statement.Key};
            """;
        return Procedure(statement.Name, $"\n{Params(statement.Parameters)}\n", body);
    }

    public string Render(CreateNestedReadStoredProcedureStatement statement)
    {
        var select = DefaultStatementTextRenderer.Instance.Render(statement.Select);
        var signature = string.Join(", ", statement.Arguments.Select(argument =>
            $"IN {argument.Parameter.Name} {TypeOf(argument.Parameter)}"));
        return Procedure(statement.Name, signature, $"  {select};");
    }

    public string Render(CreateReadStoredProcedureStatement statement)
    {
        var aliased = string.Join(", ", statement.Columns.Select(column => $"t.{column}"));
        if (statement.ByProperties.Count == 0)
            return Procedure(statement.Name, "", $"  SELECT {aliased} FROM {MysqlDriver.Quote(statement.Table)} t ORDER BY t.{statement.Key};");
        var signature = string.Join(", ", statement.ByProperties.Select(column =>
            $"IN {column} {TypeOf(statement.Parameters.FirstOrDefault(parameter => parameter.Name == column) ?? throw new InvalidOperationException($"{statement.Name}: missing parameter \"{column}\""))}"));
        return Procedure(statement.Name, signature, $"  SELECT {aliased} FROM {MysqlDriver.Quote(statement.Table)} t WHERE {Where(statement.ByProperties)};");
    }

    public string Render(CreateUpdateStoredProcedureStatement statement)
    {
        var sets = statement.Writable.Select(column => $"    t.{column}     = {column}").ToList();
        if (statement.AuditUpdated is { } audit)
        {
            var auditParam = statement.Parameters.FirstOrDefault(parameter => parameter.Name.Contains("new_updated"));
            if (auditParam is not null) sets.Add($"    t.{audit} = {auditParam.Name}");
        }
        var by = statement.ByProperties.Count > 0 ? statement.ByProperties : [statement.Key];
        return Procedure(statement.Name, $"\n{Params(statement.Parameters)}\n", $"""
          UPDATE {MysqlDriver.Quote(statement.Table)} t
          SET
        {string.Join(",\n", sets)}
          WHERE {Where(by)};
          SELECT ROW_COUNT() AS affected;
        """);
    }

    public string Render(CreateDeleteStoredProcedureStatement statement)
    {
        var by = statement.ByProperties.Count > 0 ? statement.ByProperties : [statement.Key];
        var signature = string.Join(", ", by.Select(column =>
            $"IN {column} {TypeOf(statement.Parameters.FirstOrDefault(parameter => parameter.Name == column) ?? throw new InvalidOperationException($"{statement.Name}: missing parameter \"{column}\""))}"));
        return Procedure(statement.Name, signature, $"""
          DELETE t FROM {MysqlDriver.Quote(statement.Table)} t WHERE {Where(by)};
          SELECT ROW_COUNT() AS affected;
        """);
    }

    public string Render(CreateBulkCreateStoredProcedureStatement statement)
    {
        var signature = statement.ReturnsIds
            ? $"IN {statement.Payload.Name} {TypeOf(statement.Payload)}, OUT ids JSON"
            : $"IN {statement.Payload.Name} {TypeOf(statement.Payload)}";
        var insert = $"""
          INSERT INTO {MysqlDriver.Quote(statement.Table)} ({InsertColumns(statement.Columns)})
          SELECT {SelectList(statement.Columns)}
          FROM JSON_TABLE({statement.Payload.Name}, '$[*]' COLUMNS (
            {JsonColumns(statement.Columns)}
          )) AS payload_rows;
        """;
        var body = statement.ReturnsIds
            ? $"""
            {insert}
              GET DIAGNOSTICS @n = ROW_COUNT;
              SET @first = LAST_INSERT_ID();
              SET ids = IFNULL((
                SELECT JSON_ARRAYAGG(@first + n.ord - 1)
                FROM JSON_TABLE(
                  CONCAT('[', REPEAT('null,', GREATEST(@n, 1) - 1), 'null]'),
                  '$[*]' COLUMNS (ord FOR ORDINALITY)
                ) AS n
                WHERE @n > 0 AND n.ord <= @n
              ), JSON_ARRAY());
            """
            : insert;
        return Procedure(statement.Name, signature, body);
    }

    public string Render(CreateBulkUpdateStoredProcedureStatement statement)
    {
        var match = MatchOf(statement.Match, statement.Key);
        var sets = string.Join(", ", statement.Columns.Where(column => !match.Contains(column.Name)).Select(column => Assign(column, "payload_rows")));
        var on = string.Join(" AND ", match.Select(name => Equal(statement.Columns.FirstOrDefault(column => column.Name == name), name)));
        return Procedure(statement.Name, $"IN {statement.Payload.Name} {TypeOf(statement.Payload)}", $"""
          UPDATE {MysqlDriver.Quote(statement.Table)} c
          JOIN JSON_TABLE({statement.Payload.Name}, '$[*]' COLUMNS (
            {JsonColumns(statement.Columns)}
          )) AS payload_rows ON {on}
          SET {sets};
        """);
    }

    public string Render(CreateBulkDeleteStoredProcedureStatement statement)
    {
        var match = MatchOf(statement.Match, statement.Key);
        var columns = match.Select(name => Column(statement, name)).ToArray();
        var on = string.Join(" AND ", columns.Select(column => Equal(column, column.Name)));
        return Procedure(statement.Name, $"IN {statement.Payload.Name} {TypeOf(statement.Payload)}",
            $"  DELETE c FROM {MysqlDriver.Quote(statement.Table)} c JOIN JSON_TABLE({statement.Payload.Name}, '$[*]' COLUMNS ({JsonColumns(columns)})) AS payload_rows ON {on};");
    }
}
