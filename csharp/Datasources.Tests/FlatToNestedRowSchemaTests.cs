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
    public async Task TypedDictionaryJoinSelectsKeyAndValue()
    {
        var connection = new MockConnection { Provider = "memory" };
        var command = new QueueCommand(
            connection,
            [new Row { ["id"] = 1L }],
            [new Row { ["id"] = 1L, ["contactId"] = 1L, ["key"] = "theme", ["value"] = "dark" }]);
        connection.Command = command;
        var parents = new ReadonlyRepository<Host>(connection, new() { Entity = "Host" });
        var settings = new ReadonlyRepository<Setting>(connection, new() { Entity = "Setting" });
        parents.AddEnriched(
            new("settings", "id", "contactId", "value", EnrichmentPropertyType.Dictionary, DictionaryKey: "key"),
            settings,
            new FlatToNestedEnrichmentStrategy<Host>(parents));
        var item = await parents.ReadSingle();
        Assert.Equal("dark", item!.settings["theme"]);
        Assert.Contains("key", command.Texts[1], StringComparison.Ordinal);
        Assert.Contains("value", command.Texts[1], StringComparison.Ordinal);
    }

    [Fact]
    public async Task FlatToNestedConvertsJoinDatetimeStrings()
    {
        var stamp = "2020-01-02T03:04:05.0000000Z";
        var connection = new MockConnection { Provider = "memory" };
        var command = new QueueCommand(
            connection,
            [new Row { ["id"] = 1L, ["created"] = stamp }],
            [
                new Row
                {
                    ["id"] = 1L,
                    ["created"] = stamp,
                    ["TimedAddressid"] = 10L,
                    ["contactId"] = 1L,
                    ["TimedAddresscreated"] = stamp,
                },
            ]);
        connection.Command = command;
        var converters = new Dictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>
        {
            [(typeof(string), typeof(DateTime))] = new TextToStamp(),
        };
        var parents = new ReadonlyRepository<TimedContact>(connection, new()
        {
            Entity = "TimedContact",
            RowTypeConverters = converters,
        });
        var addresses = new ReadonlyRepository<TimedAddress>(connection, new()
        {
            Entity = "TimedAddress",
            RowTypeConverters = converters,
        });
        parents.AddEnriched(
            new("addresses", "id", "contactId", Type: EnrichmentPropertyType.List),
            addresses,
            new FlatToNestedEnrichmentStrategy<TimedContact>(parents));
        var item = await parents.ReadSingle();
        var opened = new DateTime(2020, 1, 2, 3, 4, 5, DateTimeKind.Utc);
        Assert.Equal(opened, item!.created);
        Assert.Equal(opened, Assert.Single(item.addresses).created);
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

    sealed class Host
    {
        public long id { get; set; }
        public Dictionary<string, string> settings { get; set; } = [];
    }

    sealed class Setting
    {
        public long contactId { get; set; }
        public string key { get; set; } = "";
        public string value { get; set; } = "";
    }

    sealed class TimedContact
    {
        public long id { get; set; }
        public DateTime created { get; set; }
        public List<TimedAddress> addresses { get; set; } = [];
    }

    sealed class TimedAddress
    {
        public long id { get; set; }
        public long contactId { get; set; }
        public DateTime created { get; set; }
    }

    sealed class TextToStamp : TypeConverter<Value, Value>
    {
        public override Value Convert(Value from) => from is Value.Text(var text)
            ? new Value.DateTime(DateTime.Parse(text, null, System.Globalization.DateTimeStyles.RoundtripKind))
            : throw new DatasourceException($"Cannot convert {from.GetType().Name} to DateTime");
        public override Value ReverseConvert(Value to) => to;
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
