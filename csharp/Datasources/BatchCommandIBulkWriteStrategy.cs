namespace Datasources;

public sealed class BatchCommandIBulkWriteStrategy<T> : IBulkWriteStrategy<T> where T : new()
{
    const int ParameterBudget = 8000;
    const int MaxRows = 250;

    public CRUDRepository<T> Repo { get; set; } = null!;
    public ICommand Command { get; set; } = null!;
    public CRUDRepositoryOptions<T> Options { get; set; } = null!;
    CRUDRepositoryStatements? cached;

    public void Attach(ICommand command, CRUDRepositoryOptions<T> options) =>
        (Command, Options) = (command, options);

    public Task<Response> Create(IReadOnlyList<T> items) =>
        Then(WriteCreates(items), items, WriteMode.Create);

    public Task<Response> Update(IReadOnlyList<T> items, IWhere? byWhere) =>
        Then(
            byWhere is null ? WriteUpdates(items) : SendEach(items.Select(item => UpdateCommand(item, byWhere))),
            items,
            WriteMode.Update);

    public Task<Response> Delete(IReadOnlyList<T> items, IWhere? byWhere) =>
        Then(
            byWhere is null ? WriteDeletes(items) : SendEach(items.Select(item => DeleteCommand(item, byWhere))),
            items,
            WriteMode.Delete);

    async Task<Response> Then(Task<Response> write, IReadOnlyList<T> items, WriteMode mode)
    {
        var response = await write;
        await BulkWriteEnrichment.After(Repo, Options, items, mode);
        return response;
    }

    async Task<Response> WriteCreates(IReadOnlyList<T> items)
    {
        if (items.Count == 0)
            return Empty();
        var rows = new List<(string Table, IReadOnlyList<Parameter> Fields)>(items.Count);
        foreach (var item in items)
            rows.Add(await MappedInsert(item));
        var columns = ColumnsOf(rows[0].Fields);
        var needsId = Ids.Count == 1 && !columns.Contains(Ids[0]);
        var size = Math.Min(MaxRows, Math.Max(1, ParameterBudget / Math.Max(1, columns.Count)));
        var affected = 0;
        for (var at = 0; at < rows.Count; at += size)
        {
            var end = Math.Min(at + size, rows.Count);
            var fields = new IReadOnlyList<Parameter>[end - at];
            for (var offset = at; offset < end; offset++)
                fields[offset - at] = rows[offset].Fields;
            var statement = new BulkInsertStatement(rows[0].Table, columns, fields)
            {
                Returning = needsId ? Statements().SelectInsertedId(Ids[0]).Column : null
            };
            if (!needsId)
            {
                affected += (await Command.Execute(statement, statement.Parameters)).RowsAffected;
                continue;
            }
            await using var reader = await Command.ExecuteReader(statement, statement.Parameters);
            var index = 0;
            await foreach (var row in reader.Read())
            {
                var cell = row.Count == 0 ? (Value)Value.Null.Instance : row.First().Value;
                EnrichmentCells.Stamp(items[at + index], Ids[0], cell.ToObject());
                index++;
            }
            affected += end - at;
        }
        return new Response(Value.Null.Instance, affected);
    }

    async Task<Response> WriteUpdates(IReadOnlyList<T> items)
    {
        if (items.Count == 0)
            return Empty();
        var rows = items.Select(MappedUpdate).ToList();
        var set = ColumnsOf(rows[0].Fields);
        var ids = ColumnsOf(rows[0].Ids);
        return await Chunked(rows, set.Count + ids.Count, chunk =>
        {
            var statement = new BulkUpdateStatement(rows[0].Table, set, ids, [.. chunk.Select(row => (row.Fields, row.Ids))]);
            return Command.Execute(statement, statement.Parameters);
        });
    }

    async Task<Response> WriteDeletes(IReadOnlyList<T> items)
    {
        if (items.Count == 0)
            return Empty();
        var rows = items.Select(MappedDelete).ToList();
        var ids = ColumnsOf(rows[0].Ids);
        return await Chunked(rows, ids.Count, chunk =>
        {
            var statement = new BulkDeleteStatement(rows[0].Table, ids, [.. chunk.Select(row => row.Ids)]);
            return Command.Execute(statement, statement.Parameters);
        });
    }

    async Task<Response> Chunked<TRow>(IReadOnlyList<TRow> rows, int width, Func<IReadOnlyList<TRow>, Task<Response>> write)
    {
        var size = Math.Min(MaxRows, Math.Max(1, ParameterBudget / Math.Max(1, width)));
        var affected = 0;
        for (var at = 0; at < rows.Count; at += size)
        {
            var end = Math.Min(at + size, rows.Count);
            var chunk = new TRow[end - at];
            for (var index = at; index < end; index++)
                chunk[index - at] = rows[index];
            affected += (await write(chunk)).RowsAffected;
        }
        return new Response(Value.Null.Instance, affected);
    }

    async Task<Response> SendEach(IEnumerable<BulkCommand> commands)
    {
        var affected = 0;
        foreach (var command in commands)
            affected += (await Command.Execute(new Native(command.Text), command.Parameters)).RowsAffected;
        return new Response(Value.Null.Instance, affected);
    }

    async Task<(string Table, IReadOnlyList<Parameter> Fields)> MappedInsert(T item)
    {
        var record = await Repo.Write.LookupRow(Repo.Tree, item, Repo.Schema, Repo.MapColumn, Repo.Objects, Repo.Rows);
        var extras = Repo.WriteSources();
        var statement = Statements().Insert(Fields(record, col =>
            extras.Contains(col)
            || (Listed(Options.CreateProperties, col, true) && (!Ids.Contains(col) || Assigned(record, col)))));
        return (statement.Table, statement.Fields);
    }

    (string Table, IReadOnlyList<Parameter> Fields, IReadOnlyList<Parameter> Ids) MappedUpdate(T item)
    {
        var record = Reverse(item);
        var fields = Fields(record, col => Listed(Options.UpdateProperties, col, !Ids.Contains(col)), omitNull: false);
        if (fields.Count == 0)
            throw new DatasourceException("Update requires at least one non-Id field");
        var statement = Statements().Update(fields, IdWhere(record), (name, value) => Cell(name, value, true));
        return (statement.Table, statement.Fields, statement.Where?.Parameters ?? []);
    }

    (string Table, IReadOnlyList<Parameter> Ids) MappedDelete(T item)
    {
        var record = Reverse(item);
        var statement = Statements().Delete(IdWhere(record), (name, value) => Cell(name, value, true));
        return (statement.Table, statement.Where?.Parameters ?? []);
    }

    BulkCommand UpdateCommand(T item, IWhere? byWhere)
    {
        var record = Reverse(item);
        var fields = Fields(record, col => Listed(Options.UpdateProperties, col, !Ids.Contains(col)), omitNull: false);
        if (fields.Count == 0)
            throw new DatasourceException("Update requires at least one non-Id field");
        var statement = Statements().Update(fields, byWhere ?? IdWhere(record), (name, value) => Cell(name, value, byWhere is null));
        return new(DefaultStatementTextRenderer.Instance.Render(statement), statement.Parameters);
    }

    BulkCommand DeleteCommand(T item, IWhere? byWhere)
    {
        var record = Reverse(item);
        var statement = Statements().Delete(byWhere ?? IdWhere(record), (name, value) => Cell(name, value, byWhere is null));
        var parameters = statement.Where?.Parameters is { Count: > 0 } listed
            ? listed
            : DefaultStatementTextRenderer.Instance.Render(statement).Contains('$') ? Fields(record, _ => true) : [];
        return new(DefaultStatementTextRenderer.Instance.Render(statement), parameters);
    }

    CRUDRepositoryStatements Statements()
    {
        if (cached is not null)
            return cached;
        var builder = new CRUDRepositoryBuilder<T>();
        builder.Parts(Command.Connection, Options);
        return cached = builder.CRUDStatements ?? throw new DatasourceException("Statements required");
    }

    IReadOnlyList<string> Ids => Options.Ids;

    static bool Listed(IReadOnlyList<string>? list, string col, bool fallback) =>
        list is null ? fallback : list.Contains(col);

    Row Reverse(T item)
    {
        var objects = Options.ObjectConverter ?? new MetaDataRowTypeConverter<T> { ShouldCoerceId = true };
        var row = objects.ReverseConvert(item);
        return Options.RowConverter?.ReverseConvert(row) ?? row;
    }

    IReadOnlyList<Parameter> Fields(Row record, Func<string, bool> include, bool omitNull = true) =>
        [.. record.Where(pair => include(pair.Key) && Writable(pair.Key) && (!omitNull || pair.Value is not Value.Null))
            .Select(pair => new Parameter(pair.Key, Cell(pair.Key, pair.Value, fieldsApplied: true)))];

    bool Writable(string col)
    {
        var columns = Statements().ReadColumns;
        return columns.Count == 0
            || columns.Contains(col)
            || Options.PropertyMappings is { } map && columns.Any(name => map.Map(name) == col);
    }

    Value Cell(string property, Value value, bool fieldsApplied) =>
        fieldsApplied ? value
        : Options.ObjectConverter is MetaDataRowTypeConverter<T> typed
            && typed.Fields.TryGetValue(property, out var field)
            ? field.ReverseConvert(value)
            : value;

    static bool Assigned(Row record, string col) =>
        record.TryGetValue(col, out var value) && value switch
        {
            Value.Null => false,
            Value.Text(var text) => text.Length > 0,
            Value.Int(0) => false,
            _ => true
        };

    IWhere IdWhere(Row record) =>
        new Where(Ids.Select(col =>
            record.TryGetValue(col, out var value)
                ? (IExpression)new Operator.Equals(col, value)
                : throw new DatasourceException($"Missing Id value \"{col}\"")
        ).DefaultIfEmpty(new Operator.Equals(new Literal(1), new Literal(1)))
         .Aggregate((left, right) => new Operator.And(left, right)));

    List<string> ColumnsOf(IReadOnlyList<Parameter> first)
    {
        var present = first.Select(field => field.Name).Distinct().ToList();
        var schema = Statements().ReadColumns;
        if (schema.Count == 0)
            return [.. present.OrderBy(name => name, StringComparer.Ordinal)];
        var map = Options.PropertyMappings;
        string Sql(string name) => map?.Map(name) ?? name;
        var ordered = schema.Select(Sql).Where(present.Contains).Distinct().ToList();
        if (ordered.Count == 0)
            return [.. present.OrderBy(name => name, StringComparer.Ordinal)];
        return [.. ordered, .. present.Except(ordered).OrderBy(name => name, StringComparer.Ordinal)];
    }

    static Response Empty() => new(Value.Null.Instance, 0);
}
