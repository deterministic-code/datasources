using Datasources;

public sealed class AddressTypesRepository : ReadonlyRepository<Backend.Types.Datasource.AddressType>
{
    public AddressTypesRepository(IConnection connection) : base(connection, Options(connection)) { }

    private static readonly Backend.Types.Datasource.AddressType[] Cached =
    [
        new() { Id = 1, Uuid = Guid.Parse("1e75343a-f291-5115-a555-47c1f64a2c69"), Name = "Home" },
        new() { Id = 2, Uuid = Guid.Parse("17222ad6-7a4a-547c-b7c7-083cf9664323"), Name = "Work" },
    ];

    private static bool CacheMatches(IWhere where, Backend.Types.Datasource.AddressType item)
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

    public override async IAsyncEnumerable<Backend.Types.Datasource.AddressType> Read(IWhere where, ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.AddressType>? options = null)
    {
        foreach (var item in Cached)
            if (CacheMatches(where, item))
                yield return item;
        await Task.CompletedTask;
    }

    public override async Task<Backend.Types.Datasource.AddressType?> ReadSingle(IWhere where, ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.AddressType>? options = null)
    {
        await foreach (var item in Read(where, options))
            return item;
        return default;
    }

    public override async IAsyncEnumerable<Backend.Types.Datasource.AddressType> Read(
        IStatement? query = null,
        IReadOnlyList<Parameter>? parameters = null,
        ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.AddressType>? options = null)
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

    public override async Task<Backend.Types.Datasource.AddressType?> ReadSingle(
        IStatement? query = null,
        IReadOnlyList<Parameter>? parameters = null,
        ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.AddressType>? options = null)
    {
        await foreach (var item in Read(query, parameters, options))
            return item;
        return default;
    }

    public static IReadonlyRepository<Backend.Types.Datasource.AddressType> CreateReadonly(IConnection connection) =>
        new AddressTypesRepository(connection);

    public static ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.AddressType> Options(IConnection connection) =>
        new CRUDRepositoryBuilder<Backend.Types.Datasource.AddressType>()
            .Add(new()
            {
                Entity = "AddressType",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["AddressType"] = "address_types" }),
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
                Entity = "AddressType",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["AddressType"] = "address_types" }),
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
                Entity = "AddressType",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["AddressType"] = "address_types" }),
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
                Entity = "AddressType",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["AddressType"] = "address_types" }),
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
