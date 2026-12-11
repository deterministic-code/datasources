using Datasources;

public sealed class ContactSourcesRepository : ReadonlyRepository<Backend.Types.Datasource.ContactSource>
{
    public ContactSourcesRepository(IConnection connection) : base(connection, Options(connection)) { }

    private static readonly Backend.Types.Datasource.ContactSource[] Cached =
    [
        new() { Id = 1, Uuid = Guid.Parse("1d3e841c-6a99-5e61-8283-879f22e8d932"), Name = "Manual" },
        new() { Id = 2, Uuid = Guid.Parse("38dd404e-9605-5681-a425-678204a8ae48"), Name = "Imported", Description = "Loaded from a CSV or vCard import." },
        new() { Id = 3, Uuid = Guid.Parse("ef86312e-ba98-502a-90c7-96af9357a65b"), Name = "OAuth", Description = "Synced from a third-party provider." },
    ];

    private static bool CacheMatches(IWhere where, Backend.Types.Datasource.ContactSource item)
    {
        var context = new Dictionary<string, Value>
        {
            ["Id"] = Value.From(item.Id),
            ["id"] = Value.From(item.Id),
            ["Uuid"] = Value.From(item.Uuid),
            ["uuid"] = Value.From(item.Uuid),
            ["Name"] = Value.From(item.Name),
            ["name"] = Value.From(item.Name),
            ["Description"] = Value.From(item.Description),
            ["description"] = Value.From(item.Description),
        };
        return new ExpressionEvaluator().Evaluate(where, context) is Value.Bool(true);
    }

    public override async IAsyncEnumerable<Backend.Types.Datasource.ContactSource> Read(IWhere where, ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.ContactSource>? options = null)
    {
        foreach (var item in Cached)
            if (CacheMatches(where, item))
                yield return item;
        await Task.CompletedTask;
    }

    public override async Task<Backend.Types.Datasource.ContactSource?> ReadSingle(IWhere where, ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.ContactSource>? options = null)
    {
        await foreach (var item in Read(where, options))
            return item;
        return default;
    }

    public override async IAsyncEnumerable<Backend.Types.Datasource.ContactSource> Read(
        IStatement? query = null,
        IReadOnlyList<Parameter>? parameters = null,
        ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.ContactSource>? options = null)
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

    public override async Task<Backend.Types.Datasource.ContactSource?> ReadSingle(
        IStatement? query = null,
        IReadOnlyList<Parameter>? parameters = null,
        ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.ContactSource>? options = null)
    {
        await foreach (var item in Read(query, parameters, options))
            return item;
        return default;
    }

    public static IReadonlyRepository<Backend.Types.Datasource.ContactSource> CreateReadonly(IConnection connection) =>
        new ContactSourcesRepository(connection);

    public static ReadonlyRepositoryMappingOptions<Backend.Types.Datasource.ContactSource> Options(IConnection connection) =>
        new CRUDRepositoryBuilder<Backend.Types.Datasource.ContactSource>()
            .Add(new()
            {
                Entity = "ContactSource",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["ContactSource"] = "contact_sources" }),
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
                Entity = "ContactSource",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["ContactSource"] = "contact_sources" }),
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
                Entity = "ContactSource",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["ContactSource"] = "contact_sources" }),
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
                Entity = "ContactSource",
                EntityMapper = new DictionaryMapper<string>(new Dictionary<string, string> { ["ContactSource"] = "contact_sources" }),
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
