namespace Datasources;

public class ReadonlyRepository<T> : IReadonlyRepository<T>, IEnriched<T>, IEnrichmentHost where T : new()
{
    readonly IConnection? connection;
    readonly List<StoredEnrichment<T>> enrichments = [];
    readonly List<ICommandMiddleware> middlewares = [];
    readonly TypeConverter<Row, Row>? rowConverter;
    readonly TypeConverter<T, Row>? objectConverter;
    readonly IMapper<string, string> entityMappers = new IdentityMapper<string>();
    readonly IMapper<string, string> propertyMappers = new IdentityMapper<string>();
    readonly StatementMappers statementMappers = new(new IdentityMapper<string>(), new IdentityMapper<string>());
    readonly ReadonlyRepositoryStatements? readonlyStatements;
    readonly Schema schema;

    public Type Type => typeof(T);
    public bool IsSchemaRequired => false;
    public Schema Schema => schema;
    IReadOnlyList<StoredEnrichment> IEnrichmentHost.Enrichments => enrichments;
    protected bool Enriched => enrichments.Count > 0;

    public ReadonlyRepository(IConnection connection) :
        this(connection, CreateReadonlyRepositoryMappingOptions.FromType<T>()) { }

    public ReadonlyRepository(IConnection connection, ReadonlyRepositoryMappingOptions<T> options) :
        this(new ReadonlyRepositoryBuilder<T>().Parts(connection, options)) { }

    public ReadonlyRepository(BuiltRepository<T> built) :
        this(built.Connection, built.RowConverter, built.ObjectConverter, built.PropertyMappings, built.EntityMapper, built.Statements, built.Schema) { }

    protected ReadonlyRepository() => schema = new Schema(new Dictionary<string, SchemaColumn>());

    protected ReadonlyRepository(
        IConnection connection,
        TypeConverter<Row, Row>? rowConverter,
        TypeConverter<T, Row> objectConverter,
        IMapper<string, string> propertyMappers,
        IMapper<string, string> entityMappers,
        ReadonlyRepositoryStatements statements,
        Schema schema)
    {
        this.connection = connection;
        this.rowConverter = rowConverter;
        this.objectConverter = objectConverter;
        this.propertyMappers = propertyMappers;
        this.entityMappers = entityMappers;
        statementMappers = new StatementMappers(entityMappers, propertyMappers);
        readonlyStatements = statements;
        this.schema = schema;
    }

    public ReadonlyRepository<T> AddMiddleware(ICommandMiddleware middleware)
    {
        middlewares.Add(middleware);
        return this;
    }

    public IEnriched<T> AddEnriched<TRelated>(
        Enrichment enrichment,
        IReadonlyRepository<TRelated> via,
        IReadonlyEnrichmentStrategy<T>? strategy = null)
    {
        var chosen = strategy ?? new LoadLevelOrderReadonlyEnrichmentStrategy<T>();
        enrichments.Add(new StoredEnrichment<T>(enrichment, new ReadEnrichment<T, TRelated>(via, chosen)));
        return this;
    }

    public virtual IAsyncEnumerable<T> Read(IWhere where, ReadonlyRepositoryMappingOptions<T>? options = null) =>
        Read(CompileStatement(where), null, options);

    public virtual Task<T?> ReadSingle(IWhere where, ReadonlyRepositoryMappingOptions<T>? options = null) =>
        ReadSingle(CompileStatement(where), null, options);

    public virtual IAsyncEnumerable<T> Read(
        IStatement? query = null,
        IReadOnlyList<Parameter>? parameters = null,
        ReadonlyRepositoryMappingOptions<T>? options = null)
    {
        var mappers = Mappers(options);
        var objects = Objects(options);
        return Items(ReadTracked(
            mappers.Apply(query, (name, cell) => Cell(name, cell, false, options)),
            parameters,
            mappers,
            Rows(options),
            objects,
            options));
    }

    public virtual async Task<T?> ReadSingle(
        IStatement? query = null,
        IReadOnlyList<Parameter>? parameters = null,
        ReadonlyRepositoryMappingOptions<T>? options = null) =>
        await Read(query, parameters, options).FirstOrDefaultAsync() ?? default;

        protected ICommand Command()
    {
        var command = middlewares.Aggregate(
            (connection ?? throw new DatasourceException("Connection required")).CreateCommand(),
            (next, middleware) => next.AddMiddleware(middleware));
        command.Schema = new Schema(schema.Columns
            .SelectMany(pair => new[] { pair, KeyValuePair.Create(propertyMappers.Map(pair.Key), pair.Value) })
            .GroupBy(pair => pair.Key)
            .ToDictionary(group => group.Key, group => group.First().Value));
        return command;
    }

    async Task EnsureOpen()
    {
        var connection = this.connection ?? throw new DatasourceException("Connection required");
        if (!connection.IsOpen) await connection.Open();
    }

    ReadonlyRepositoryStatements ReadonlyStatements =>
        readonlyStatements ?? throw new DatasourceException("Statements required");

    protected TypeConverter<Row, Row>? RowConverter => rowConverter;

    protected TypeConverter<T, Row> ObjectConverter =>
        objectConverter ?? throw new DatasourceException("Object converter required");

    protected string Column(string property) => statementMappers.Column(property);

    protected Value Cell(string property, Value value, bool fieldsApplied) =>
        Cell(property, value, fieldsApplied, (ReadonlyRepositoryMappingOptions<T>?)null);

    Value Cell(string property, Value value, bool fieldsApplied, ReadonlyRepositoryMappingOptions<T>? options) =>
        fieldsApplied ? value
        : Field(property, options?.ObjectConverter ?? objectConverter)?.ReverseConvert(value) ?? value;

    static TypeConverter<Value, Value>? Field(string property, TypeConverter<T, Row>? objects) =>
        objects is MetaDataRowTypeConverter<T> typed && typed.Fields.TryGetValue(property, out var field) ? field
        : null;

    StatementMappers Mappers(ReadonlyRepositoryMappingOptions<T>? options) =>
        options?.EntityMapper is null && options?.PropertyMappings is null
            ? statementMappers
            : new StatementMappers(
                options?.EntityMapper ?? entityMappers,
                options?.PropertyMappings ?? propertyMappers);

    TypeConverter<Row, Row>? Rows(ReadonlyRepositoryMappingOptions<T>? options) =>
        options?.RowConverter ?? rowConverter;

    TypeConverter<T, Row> Objects(ReadonlyRepositoryMappingOptions<T>? options) =>
        options?.ObjectConverter ?? ObjectConverter;

    private IAsyncEnumerable<(T Item, Row? Source)> ReadTracked(
        IStatement? query,
        IReadOnlyList<Parameter>? parameters,
        StatementMappers mappers,
        TypeConverter<Row, Row>? rows,
        TypeConverter<T, Row> objects,
        ReadonlyRepositoryMappingOptions<T>? options) =>
        Apply(ReadItems(query, parameters ?? (query as ISelectStatement)?.Where?.Parameters, mappers, rows, objects), options);

    private IAsyncEnumerable<(T Item, Row? Source)> Apply(
        IAsyncEnumerable<(T Item, Row? Source)> pairs,
        ReadonlyRepositoryMappingOptions<T>? options) =>
        Fills(options) ? Sourced(pairs, options) : pairs;

    private async IAsyncEnumerable<(T Item, Row? Source)> ReadItems(
        IStatement? query,
        IReadOnlyList<Parameter>? parameters,
        StatementMappers mappers,
        TypeConverter<Row, Row>? rows,
        TypeConverter<T, Row> objects)
    {
        await EnsureOpen();
        var reader = await Command().ExecuteReader(
            query ?? (ReadonlyStatements.Select() is SelectStatement typed
                ? mappers.Apply(typed, (name, cell) => Cell(name, cell, false, (ReadonlyRepositoryMappingOptions<T>?)null))!
                : ReadonlyStatements.Select()),
            parameters);
        try
        {
            string[]? keys = null;
            string[]? names = null;
            var identity = true;
            while (await reader.Next())
            {
                var current = reader.Current ?? throw new DatasourceException("Reader current must be a row");
                PlanNames(current, mappers, ref keys, ref names, ref identity);
                var converted = ConvertRow(current, keys!, names!, identity, rows);
                yield return (objects.Convert(converted), converted);
            }
        }
        finally
        {
            if (reader is IAsyncDisposable disposable)
                await disposable.DisposeAsync();
        }
    }

    private async IAsyncEnumerable<(T Item, Row? Source)> Sourced(
        IAsyncEnumerable<(T Item, Row? Source)> pairs,
        ReadonlyRepositoryMappingOptions<T>? options)
    {
        var items = new List<T>();
        var sources = new List<Row?>();
        await foreach (var (item, source) in pairs)
        {
            items.Add(item);
            sources.Add(source);
        }
        await Enrich(items, sources, options);
        var paired = items.Count == sources.Count;
        for (var i = 0; i < items.Count; i++)
            yield return (items[i], paired ? sources[i] : null);
    }

    private async Task Enrich(
        IList<T> parents,
        IReadOnlyList<Row?>? sources,
        ReadonlyRepositoryMappingOptions<T>? options)
    {
        if (options?.Enrichment is { } strategy)
        {
            await strategy.Apply(this, new Enrichment("", "", ""), parents, sources);
            return;
        }
        foreach (var entry in enrichments)
            await entry.Read.ApplySelected(entry.Enrichment, parents, sources, options?.Enrich);
    }

    bool Fills(ReadonlyRepositoryMappingOptions<T>? options)
    {
        if (options?.Enrichment is not null) return true;
        if (!Enriched) return false;
        return enrichments.Any(entry => entry.Read.Selected(entry.Enrichment, options?.Enrich));
    }

    private static async IAsyncEnumerable<T> Items(IAsyncEnumerable<(T Item, Row? Source)> pairs)
    {
        await foreach (var (item, _) in pairs)
            yield return item;
    }

    private ISelectStatement CompileStatement(IWhere where) =>
        readonlyStatements is { } sql ? sql.Select(where) : new SelectStatement(new() { Where = where });

    private static void PlanNames(
        Row row,
        StatementMappers mappers,
        ref string[]? keys,
        ref string[]? names,
        ref bool identity)
    {
        if (keys is not null && names is not null && keys.Length == row.Count && SameKeys(row, keys))
            return;
        keys = [.. row.Select(pair => pair.Key)];
        names = [.. keys.Select(mappers.Property)];
        identity = keys.Length == names.Length && keys.Zip(names).All(pair => pair.First == pair.Second);
    }

    private static Row ConvertRow(
        Row row,
        string[] keys,
        string[] names,
        bool identity,
        TypeConverter<Row, Row>? rows) =>
        rows is RowTypeConverter typed
            ? typed.ConvertNamed(row, names, identity)
            : ConvertAfterRename(row, keys, names, identity, rows);

    private static Row ConvertAfterRename(
        Row row,
        string[] keys,
        string[] names,
        bool identity,
        TypeConverter<Row, Row>? rows)
    {
        var renamed = identity ? row : Remap(row, keys, names);
        return rows?.Convert(renamed) ?? renamed;
    }

    private static Row Remap(Row row, string[] keys, string[] names)
    {
        var renamed = new Row();
        for (var index = 0; index < keys.Length; index++)
            renamed[names[index]] = row[keys[index]];
        return renamed;
    }

    static bool SameKeys(Row row, string[] keys)
    {
        var index = 0;
        foreach (var (key, _) in row)
        {
            if (index == keys.Length || keys[index] != key) return false;
            index++;
        }
        return index == keys.Length;
    }

}
