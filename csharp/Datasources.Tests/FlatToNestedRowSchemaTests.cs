using Datasources;

namespace Datasources.Tests;

public class FlatToNestedRowSchemaTests
{
    static Schema Named(params (string Name, bool IsId)[] columns) =>
        new(columns.ToDictionary(
            column => column.Name,
            column => new SchemaColumn("string", IsId: column.IsId),
            StringComparer.Ordinal));

    static Schema Empty => new(new Dictionary<string, SchemaColumn>());

    static CRUDRepositoryOptions<Row> Options(string entity, Schema schema) =>
        new()
        {
            Entity = entity,
            Schema = schema,
            Ids = ["id"],
        };

    [Fact]
    public async Task EmptyRowSchemaCannotJoinWithoutTheSourceKey()
    {
        var connection = new MockConnection { Provider = "memory" };
        var command = new QueueCommand(connection, [new Row { ["id"] = 1L }]);
        connection.Command = command;
        var parents = new CRUDRepository<Row>(connection, Options("Contact", Empty));
        var children = new CRUDRepository<Row>(connection, Options("Address", Empty));
        parents.AddEnriched(
            new("addresses", "id", "contactId", Type: EnrichmentPropertyType.List),
            children,
            new FlatToNestedEnrichmentStrategy<Row>(parents));
        await Assert.ThrowsAsync<KeyNotFoundException>(() => parents.ReadSingle());
    }

    [Fact]
    public async Task RowSchemaKeepsEachListChildInTheJoin()
    {
        var connection = new MockConnection { Provider = "memory" };
        var command = new QueueCommand(
            connection,
            [new Row { ["id"] = 1L }],
            [
                new Row
                {
                    ["id"] = 1L,
                    ["Rowid"] = 10L,
                    ["contactId"] = 1L,
                    ["city"] = "Town",
                },
            ]);
        connection.Command = command;
        var parents = new CRUDRepository<Row>(connection, Options("Contact", Named(("id", true))));
        var children = new CRUDRepository<Row>(
            connection,
            Options("Address", Named(("id", true), ("contactId", false), ("city", false))));
        parents.AddEnriched(
            new("addresses", "id", "contactId", Type: EnrichmentPropertyType.List),
            children,
            new FlatToNestedEnrichmentStrategy<Row>(parents));
        await parents.ReadSingle();
        Assert.Contains("city", command.Texts[1], StringComparison.Ordinal);
        Assert.DoesNotContain("Count", command.Texts[1], StringComparison.Ordinal);
    }

    [Fact]
    public async Task EmptyRowSchemaCannotJoinADictionary()
    {
        var connection = new MockConnection { Provider = "memory" };
        var command = new QueueCommand(connection, [new Row { ["id"] = 1L }]);
        connection.Command = command;
        var parents = new CRUDRepository<Row>(connection, Options("Contact", Empty));
        var settings = new CRUDRepository<Row>(connection, Options("ContactSettings", Empty));
        parents.AddEnriched(
            new("settings", "id", "contactId", "value", EnrichmentPropertyType.Dictionary, DictionaryKey: "key"),
            settings,
            new FlatToNestedEnrichmentStrategy<Row>(parents));
        await Assert.ThrowsAsync<KeyNotFoundException>(() => parents.ReadSingle());
    }

    [Fact]
    public void SchemaOfOmitsStringFields()
    {
        var schema = SchemaOf.From<Street>();
        Assert.False(schema.Columns.ContainsKey("city"));
        Assert.True(schema.Columns.ContainsKey("id"));
        Assert.Empty(SchemaOf.From<Row>().Columns);
    }

    sealed class Street
    {
        public long id { get; set; }
        public long contact_id { get; set; }
        public string city { get; set; } = "";
    }

    sealed class QueueCommand : CommandMiddlewareHost, ICommand
    {
        readonly Queue<IReadOnlyList<Row>> batches;
        public IConnection Connection { get; }
        public List<string> Texts { get; } = [];

        public QueueCommand(IConnection connection, params IReadOnlyList<Row>[] batches)
        {
            Connection = connection;
            this.batches = new(batches);
        }

        public Task<IReader<Row>> ExecuteReader(Native text, IReadOnlyList<Parameter>? parameters = null)
        {
            Texts.Add(text.Text);
            return Task.FromResult<IReader<Row>>(
                new MockReader<Row>(batches.Count > 0 ? batches.Dequeue() : []));
        }

        public Task<Response> Execute(Native text, IReadOnlyList<Parameter>? parameters = null) =>
            Task.FromResult(new Response(Value.Null.Instance, 0));
    }
}
