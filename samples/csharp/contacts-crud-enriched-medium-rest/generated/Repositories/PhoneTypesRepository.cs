using Datasources;

public sealed class PhoneTypesRepository : ReadonlyRepository<Backend.Types.Datasource.PhoneType>
{
    public PhoneTypesRepository(IConnection connection) : base(connection, Options(connection)) { }

    private static readonly Backend.Types.Datasource.PhoneType[] Cached =
    [
        new() { Id = 1, Uuid = Guid.Parse("775f24d4-e8cb-505c-9671-1d53c44f2780"), Name = "Mobile" },
    ];

    private static bool CacheMatches(IWhere where, Backend.Types.Datasource.PhoneType item)
    {
        var context = new Dictionary<string, Value>
        {
            ["Id"] = Value.From(item.Id),
            ["id"] = Value.From(item.Id),
            ["Uuid"] = Value.From(item.Uuid),
            ["uuid"] = Value.From(item.Uuid),
            ["Name"] = Value.From(item.Name),
            ["name"] = Value.From(item.Name),
        };
        return new ExpressionEvaluator().Evaluate(where, context) is Value.Bool(true);
    }

    public override async IAsyncEnumerable<Backend.Types.Datasource.PhoneType> Read(IWhere where, ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.PhoneType>? options = null)
    {
        foreach (var item in Cached)
            if (CacheMatches(where, item))
                yield return item;
        await Task.CompletedTask;
    }

    public override async Task<Backend.Types.Datasource.PhoneType?> ReadSingle(IWhere where, ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.PhoneType>? options = null)
    {
        await foreach (var item in Read(where, options))
            return item;
        return default;
    }

    public override async IAsyncEnumerable<Backend.Types.Datasource.PhoneType> Read(
        IStatement? query = null,
        IReadOnlyList<Parameter>? parameters = null,
        ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.PhoneType>? options = null)
    {
        if (query is IWhere where)
        {
            await foreach (var item in Read(where, options))
                yield return item;
            yield break;
        }
        foreach (var item in Cached)
            yield return item;
        await Task.CompletedTask;
    }

    public override async Task<Backend.Types.Datasource.PhoneType?> ReadSingle(
        IStatement? query = null,
        IReadOnlyList<Parameter>? parameters = null,
        ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.PhoneType>? options = null)
    {
        await foreach (var item in Read(query, parameters, options))
            return item;
        return default;
    }

    public static IReadonlyRepository<Backend.Types.Datasource.PhoneType> CreateReadonly(IConnection connection) =>
        new PhoneTypesRepository(connection);

    public static ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.PhoneType> Options(IConnection connection) =>
        new CRUDRepositoryBuilder<Backend.Types.Datasource.PhoneType>()
            .Add(new()
            {
                Entity = "PhoneType",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["PhoneType"] = "phone_types" }),
                PropertyMappings = new DictionaryMapper<string>(new Dictionary<string, string>
                {
                    ["Id"] = "id",
                    ["Uuid"] = "uuid",
                    ["Created"] = "created",
                    ["Updated"] = "updated",
                    ["Version"] = "version",
                    ["Name"] = "name",
                    ["Description"] = "description",
                }),
                ReadProperties = ["Id", "Uuid", "Created", "Updated", "Version", "Name", "Description"],
                Schema = new(new Dictionary<string, SchemaColumn>
                {
                    ["Id"] = new("integer", false, false, true),
                    ["Uuid"] = new("uuid", false, true),
                    ["Created"] = new("datetime", false, true),
                    ["Updated"] = new("datetime", false, true),
                    ["Version"] = new("binary", false, true),
                    ["Name"] = new("string", false, false),
                    ["Description"] = new("string", true, false),
                }),
            })
            .Add("sqlite", new()
            {
                Entity = "PhoneType",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["PhoneType"] = "phone_types" }),
                PropertyMappings = new DictionaryMapper<string>(new Dictionary<string, string>
                {
                    ["Id"] = "id",
                    ["Uuid"] = "uuid",
                    ["Created"] = "created",
                    ["Updated"] = "updated",
                    ["Version"] = "version",
                    ["Name"] = "name",
                    ["Description"] = "description",
                }),
                ReadProperties = ["Id", "Uuid", "Created", "Updated", "Version", "Name", "Description"],
                Schema = new(new Dictionary<string, SchemaColumn>
                {
                    ["Id"] = new("integer", false, false, true),
                    ["Uuid"] = new("uuid", false, true),
                    ["Created"] = new("datetime", false, true),
                    ["Updated"] = new("datetime", false, true),
                    ["Version"] = new("binary", false, true),
                    ["Name"] = new("string", false, false),
                    ["Description"] = new("string", true, false),
                }),
            })
            .Add("mysql", new()
            {
                Entity = "PhoneType",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["PhoneType"] = "phone_types" }),
                PropertyMappings = new DictionaryMapper<string>(new Dictionary<string, string>
                {
                    ["Id"] = "id",
                    ["Uuid"] = "uuid",
                    ["Created"] = "created",
                    ["Updated"] = "updated",
                    ["Version"] = "version",
                    ["Name"] = "name",
                    ["Description"] = "description",
                }),
                ReadProperties = ["Id", "Uuid", "Created", "Updated", "Version", "Name", "Description"],
                Schema = new(new Dictionary<string, SchemaColumn>
                {
                    ["Id"] = new("integer", false, false, true),
                    ["Uuid"] = new("uuid", false, true),
                    ["Created"] = new("datetime", false, true),
                    ["Updated"] = new("datetime", false, true),
                    ["Version"] = new("binary", false, true),
                    ["Name"] = new("string", false, false),
                    ["Description"] = new("string", true, false),
                }),
            })
            .Add("postgres", new()
            {
                Entity = "PhoneType",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["PhoneType"] = "phone_types" }),
                PropertyMappings = new DictionaryMapper<string>(new Dictionary<string, string>
                {
                    ["Id"] = "id",
                    ["Uuid"] = "uuid",
                    ["Created"] = "created",
                    ["Updated"] = "updated",
                    ["Version"] = "version",
                    ["Name"] = "name",
                    ["Description"] = "description",
                }),
                ReadProperties = ["Id", "Uuid", "Created", "Updated", "Version", "Name", "Description"],
                Schema = new(new Dictionary<string, SchemaColumn>
                {
                    ["Id"] = new("integer", false, false, true),
                    ["Uuid"] = new("uuid", false, true),
                    ["Created"] = new("datetime", false, true),
                    ["Updated"] = new("datetime", false, true),
                    ["Version"] = new("binary", false, true),
                    ["Name"] = new("string", false, false),
                    ["Description"] = new("string", true, false),
                }),
            })
            .For(connection);
}
