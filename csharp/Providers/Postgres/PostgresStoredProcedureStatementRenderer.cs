using Datasources;

namespace Datasources.Postgres;

internal sealed class PostgresStoredProcedureStatementRenderer
{
    static string TypeOf(RoutineParameter parameter) => PostgresDriver.NativeType(parameter);

    static string Params(IReadOnlyList<RoutineParameter> list) =>
        string.Join(",\n", list.Select(parameter => $"  {parameter.Name} {TypeOf(parameter)}"));

    static bool Binary(RoutineParameter parameter) =>
        parameter.Type.Equals("binary", StringComparison.OrdinalIgnoreCase);

    static string JsonType(RoutineParameter parameter) =>
        Binary(parameter) ? "text"
        : PostgresDriver.ColumnTypes.TryGetValue(parameter.Type, out var sql) ? sql
        : parameter.Type;

    static string Quote(string name) => PostgresDriver.Quote(name);

    static IReadOnlyList<string> MatchOf(IReadOnlyList<string>? match, string key) =>
        match is { Count: > 0 } keys ? keys : [key];

    static string Recordset(IReadOnlyList<RoutineParameter> columns) =>
        string.Join(", ", columns.Select(column => $"{Quote(column.Name)} {JsonType(column)}"));

    static string InsertColumns(IReadOnlyList<RoutineParameter> columns) =>
        string.Join(", ", columns.Select(column => Quote(column.Name)));

    static string SelectList(IReadOnlyList<RoutineParameter> columns) =>
        string.Join(", ", columns.Select(column => Binary(column) ? $"decode({Quote(column.Name)}, 'base64')" : Quote(column.Name)));

    static string Assign(RoutineParameter column) =>
        Binary(column)
            ? $"{Quote(column.Name)} = decode(x.{Quote(column.Name)}, 'base64')"
            : $"{Quote(column.Name)} = x.{Quote(column.Name)}";

    static RoutineParameter Column(CreateBulkDeleteStoredProcedureStatement statement, string name) =>
        statement.Columns.FirstOrDefault(column => column.Name == name)
        ?? throw new InvalidOperationException($"{statement.Name}: missing key column \"{name}\"");

    public string Render(CreateCreateStoredProcedureStatement statement) =>
        $"""
        CREATE OR REPLACE FUNCTION {statement.Name}(
        {Params(statement.Parameters)}
        ) RETURNS {PostgresDriver.NativeSpec(statement.KeyType)} LANGUAGE plpgsql AS $$
        DECLARE
          new_id {PostgresDriver.NativeSpec(statement.KeyType)};
        BEGIN
          INSERT INTO {PostgresDriver.Quote(statement.Table)} ({string.Join(", ", statement.Parameters.Select(parameter => parameter.Name))})
          VALUES ({string.Join(", ", statement.Parameters.Select(parameter => parameter.Name))})
          RETURNING {statement.Key} INTO new_id;
          RETURN new_id;
        END;
        $$
        """;

    public string Render(CreateNestedReadStoredProcedureStatement statement)
    {
        var select = DefaultStatementTextRenderer.Instance.Render(statement.Select);
        var signature = string.Join(", ", statement.Arguments.Select(argument =>
            $"{argument.Parameter.Name} {TypeOf(argument.Parameter)}"));
        return $"""
            CREATE OR REPLACE FUNCTION {statement.Name}({signature}) RETURNS SETOF RECORD
            LANGUAGE sql AS $$ {select}; $$
            """;
    }

    public string Render(CreateReadStoredProcedureStatement statement)
    {
        var aliased = string.Join(", ", statement.Columns.Select(column => $"t.{column}"));
        if (statement.ByProperties.Count == 0)
            return $"""
                CREATE OR REPLACE FUNCTION {statement.Name}() RETURNS SETOF {PostgresDriver.Quote(statement.Table)}
                LANGUAGE sql AS $$ SELECT {aliased} FROM {PostgresDriver.Quote(statement.Table)} t ORDER BY t.{statement.Key}; $$
                """;
        var signature = string.Join(", ", statement.ByProperties.Select(column =>
            $"{column} {TypeOf(statement.Parameters.FirstOrDefault(parameter => parameter.Name == column) ?? throw new InvalidOperationException($"{statement.Name}: missing parameter \"{column}\""))}"));
        var pred = string.Join(" AND ", statement.ByProperties.Select(column => $"t.{column} = {statement.Name}.{column}"));
        return $"""
            CREATE OR REPLACE FUNCTION {statement.Name}({signature}) RETURNS SETOF {PostgresDriver.Quote(statement.Table)}
            LANGUAGE sql AS $$ SELECT {aliased} FROM {PostgresDriver.Quote(statement.Table)} t WHERE {pred}; $$
            """;
    }

    public string Render(CreateUpdateStoredProcedureStatement statement)
    {
        var sets = statement.Writable.Select(column => $"    {column} = {statement.Name}.{column}").ToList();
        if (statement.AuditUpdated is { } audit)
        {
            var auditParam = statement.Parameters.FirstOrDefault(parameter => parameter.Name.Contains("new_updated"));
            if (auditParam is not null) sets.Add($"    {audit} = {statement.Name}.{auditParam.Name}");
        }
        var by = statement.ByProperties.Count > 0 ? statement.ByProperties : [statement.Key];
        var pred = string.Join(" AND ", by.Select(column => $"t.{column} = {statement.Name}.{column}"));
        return $"""
            CREATE OR REPLACE FUNCTION {statement.Name}(
            {Params(statement.Parameters)}
            ) RETURNS INT LANGUAGE plpgsql AS $$
            DECLARE
              affected INT;
            BEGIN
              UPDATE {PostgresDriver.Quote(statement.Table)} t
              SET
            {string.Join(",\n", sets)}
              WHERE {pred};
              GET DIAGNOSTICS affected = ROW_COUNT;
              RETURN affected;
            END;
            $$
            """;
    }

    public string Render(CreateDeleteStoredProcedureStatement statement)
    {
        var by = statement.ByProperties.Count > 0 ? statement.ByProperties : [statement.Key];
        var signature = string.Join(", ", by.Select(column =>
            $"{column} {TypeOf(statement.Parameters.FirstOrDefault(parameter => parameter.Name == column) ?? throw new InvalidOperationException($"{statement.Name}: missing parameter \"{column}\""))}"));
        var pred = string.Join(" AND ", by.Select(column => $"t.{column} = {statement.Name}.{column}"));
        return $"""
            CREATE OR REPLACE FUNCTION {statement.Name}({signature}) RETURNS INT LANGUAGE plpgsql AS $$
            DECLARE
              affected INT;
            BEGIN
              DELETE FROM {PostgresDriver.Quote(statement.Table)} t WHERE {pred};
              GET DIAGNOSTICS affected = ROW_COUNT;
              RETURN affected;
            END;
            $$
            """;
    }

    public string Render(CreateBulkCreateStoredProcedureStatement statement)
    {
        var insert = $"""
              INSERT INTO {PostgresDriver.Quote(statement.Table)} ({InsertColumns(statement.Columns)})
              SELECT {SelectList(statement.Columns)}
              FROM jsonb_to_recordset({statement.Payload.Name}) AS x({Recordset(statement.Columns)})
            """;
        if (!statement.ReturnsIds)
            return $"""
                CREATE OR REPLACE PROCEDURE {statement.Name}({statement.Payload.Name} jsonb)
                LANGUAGE plpgsql AS $$
                BEGIN
                {insert};
                END;
                $$
                """;
        var key = Quote(statement.Key);
        return $"""
            CREATE OR REPLACE PROCEDURE {statement.Name}({statement.Payload.Name} jsonb, INOUT ids jsonb DEFAULT NULL)
            LANGUAGE plpgsql AS $$
            BEGIN
              WITH inserted AS (
            {insert}
                RETURNING {key}
              )
              SELECT COALESCE(jsonb_agg({key}), '[]'::jsonb) INTO ids FROM inserted;
            END;
            $$
            """;
    }

    public string Render(CreateBulkUpdateStoredProcedureStatement statement)
    {
        var match = MatchOf(statement.Match, statement.Key);
        var sets = string.Join(", ", statement.Columns.Where(column => !match.Contains(column.Name)).Select(Assign));
        var where = string.Join(" AND ", match.Select(name => $"t.{Quote(name)} = x.{Quote(name)}"));
        return $"""
            CREATE OR REPLACE PROCEDURE {statement.Name}({statement.Payload.Name} jsonb)
            LANGUAGE plpgsql AS $$
            BEGIN
              UPDATE {PostgresDriver.Quote(statement.Table)} t SET
                {sets}
              FROM jsonb_to_recordset({statement.Payload.Name}) AS x({Recordset(statement.Columns)})
              WHERE {where};
            END;
            $$
            """;
    }

    public string Render(CreateBulkDeleteStoredProcedureStatement statement)
    {
        var match = MatchOf(statement.Match, statement.Key);
        var columns = match.Select(name => Column(statement, name)).ToArray();
        var where = string.Join(" AND ", match.Select(name => $"t.{Quote(name)} = x.{Quote(name)}"));
        return $"""
            CREATE OR REPLACE PROCEDURE {statement.Name}({statement.Payload.Name} jsonb)
            LANGUAGE plpgsql AS $$
            BEGIN
              DELETE FROM {PostgresDriver.Quote(statement.Table)} t
              USING jsonb_to_recordset({statement.Payload.Name}) AS x({Recordset(columns)})
              WHERE {where};
            END;
            $$
            """;
    }
}
