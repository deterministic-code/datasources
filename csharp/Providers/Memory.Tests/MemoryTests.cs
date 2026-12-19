using Datasources;
using Datasources.Memory;

namespace Datasources.Memory.Tests;

[Collection("DatasourceFactory")]
public class MemoryTests
{
    public MemoryTests()
    {
        DatasourceFactory.Reset();
        DatasourceFactory.Register("memory", new MemoryDriver());
    }

    [Fact]
    public void FilterHelpers()
    {
        Assert.Empty(MemoryEngine.ParseFilter(null));
        Assert.Empty(MemoryEngine.ParseFilter(""));
        Assert.Equal(new Value.Int(1), MemoryEngine.ParseFilter("{\"id\":1}")["id"]);
        Assert.Throws<DatasourceException>(() => MemoryEngine.ParseFilter("[]"));
        Assert.Throws<DatasourceException>(() => MemoryEngine.ParseFilter("1"));
        Assert.True(MemoryEngine.Matches(new Row { ["id"] = 1 }, new Row()));
        Assert.False(MemoryEngine.Matches(new Row(), new Row { ["id"] = 1 }));
        Assert.IsType<Value.Text>(MemoryEngine.JsonValueToValue(new System.Text.Json.Nodes.JsonArray()));
        Assert.Equal(new Value.Bool(true), MemoryEngine.JsonValueToValue(System.Text.Json.Nodes.JsonValue.Create(true)));
        Assert.Equal(new Value.Int(1), MemoryEngine.JsonValueToValue(System.Text.Json.Nodes.JsonValue.Create(1L)));
        Assert.Equal(new Value.Float(1.5), MemoryEngine.JsonValueToValue(System.Text.Json.Nodes.JsonValue.Create(1.5)));
        Assert.Equal(new Value.Text("x"), MemoryEngine.JsonValueToValue(System.Text.Json.Nodes.JsonValue.Create("x")));
    }

    [Fact]
    public async Task StoreAndConnection()
    {
        var engine = new MemoryEngine();
        engine.Seed(new List<Dictionary<string, Value>> { new() { ["id"] = 1 } }, "");
        engine.Seed(new List<Dictionary<string, Value>> { new() { ["id"] = 2 } }, "");
        engine.Seed(new Dictionary<string, List<Dictionary<string, Value>>>
        {
            ["users"] = [new() { ["id"] = 3 }],
            ["posts"] = [new() { ["id"] = 4 }],
        }, "");
        engine.Seed(new Dictionary<string, List<Dictionary<string, Value>>>
        {
            ["users"] = [new() { ["id"] = 9 }],
        }, "");
        Assert.Single(engine.GetCollection(""));
        Assert.Single(engine.GetCollection("users"));
        Assert.Equal(new Value.Int(3), engine.GetCollection("users")[0]["id"]);

        var conn = new MemoryConnection(new MemoryConnectionOptions
        {
            Engine = engine,
            Data = new List<Dictionary<string, Value>> { new() { ["id"] = 8 } },
        });
        await conn.Open();
        Assert.Single(conn.GetCollection());
        await conn.Close();
        Assert.Throws<DatasourceException>(() => conn.EnsureOpen());
        await Assert.ThrowsAsync<DatasourceException>(() => new MemoryConnection().StartTransaction());

        var named = new MemoryConnection(new MemoryConnectionOptions
        {
            Collection = "users",
            Data = new Dictionary<string, List<Dictionary<string, Value>>>
            {
                ["users"] = [new() { ["name"] = "a" }],
            },
        });
        await named.Open();
        Assert.Equal("a", named.GetCollection()[0]["name"]);

        var empty = new MemoryConnection();
        await empty.Open();
        Assert.Empty(empty.GetCollection());
    }

    [Fact]
    public async Task TransactionsAndCrud()
    {
        var conn = new MemoryConnection(new MemoryConnectionOptions
        {
            Data = new List<Dictionary<string, Value>> { new() { ["id"] = 1, ["name"] = "a" } },
        });
        await conn.Open();
        var txn = await conn.StartTransaction();
        conn.GetCollection().Add(new Row { ["id"] = 2 });
        await txn.Abort();
        Assert.Single(conn.GetCollection());

        var committed = await conn.StartTransaction();
        conn.GetCollection().Add(new Row { ["id"] = 2 });
        await committed.Commit();
        Assert.Equal(2, conn.GetCollection().Count);

        var repo = new CRUDRepository<Dictionary<string, Value>>(conn);
        var command = new MemoryCommand(conn);
        Assert.NotNull(await repo.ReadSingle());
        Assert.Null(await repo.ReadSingle(new WhereText("{\"id\":9}")));
        Assert.NotEmpty(await repo.Read(new WhereText("{\"id\":1}")).ToListAsync());
        var inserted = await repo.Create(new Row { ["id"] = 4, ["name"] = "d" });
        Assert.Equal(new Value.Int(4), inserted["id"]);
        var updated = await repo.Update(new Row { ["id"] = 4, ["name"] = "D" });
        Assert.Equal(1, updated.RowsAffected);
        var updatedByWhere = await repo.Update(new Row { ["name"] = "Z" }, new WhereText("{\"id\":4}"));
        Assert.Equal(1, updatedByWhere.RowsAffected);
        var removed = await repo.Delete(new Row { ["id"] = 4 });
        Assert.Equal(1, removed.RowsAffected);
        await command.Execute("insert", [new Parameter("id", 5)]);
        await command.Execute("update", [new Parameter("id", 5), new Parameter("$where", "{\"id\":5}")]);
        await command.Execute("delete", [new Parameter("id", 5)]);
        await command.Execute("delete");
        await Assert.ThrowsAsync<DatasourceException>(() => command.Execute("nope"));
        var empty = await Assert.ThrowsAsync<InvalidOperationException>(() => command.Execute(""));
        Assert.Equal("empty command", empty.Message);
        await command.ExecuteReader("", [new Parameter("name", "a")]);

        var closed = new MemoryConnection();
        await Assert.ThrowsAsync<DatasourceException>(() => new MemoryCommand(closed).ExecuteReader(""));
        await Assert.ThrowsAsync<DatasourceException>(() => new MemoryCommand(closed).Execute("insert"));
        var opened = await new CRUDRepository<Dictionary<string, Value>>(closed)
            .Create(new Row { ["id"] = 1, ["name"] = "a" });
        Assert.True(closed.IsOpen);
        Assert.Equal(new Value.Int(1), opened["id"]);

        var ds = new Datasource("memory", new Of(() => new MemoryConnection(new MemoryConnectionOptions { Data = new List<Dictionary<string, Value>>() })));
        Assert.Equal("memory", ds.Provider);
        var created = await ds.CreateConnection();
        await ((MemoryConnection)created).Open();
        var bound = Assert.IsType<MemoryCommand>(await ds.CreateCommand(created));
        Assert.Same(created, bound.Connection);
        await bound.Execute("insert", [new Parameter("id", 99)]);
        await bound.ExecuteReader("");
        await Assert.ThrowsAsync<DatasourceException>(() => ds.CreateCommand());
        ds.CreateRepository<Dictionary<string, Value>>(created);
        ds.CreateRepository<Dictionary<string, Value>>();
        Assert.Equal("memory", DatasourceFactory.Create(new Dictionary<string, string?> { ["PROVIDER"] = "memory" }).Provider);

        var shared = new MemoryEngine();
        var a = new MemoryConnection(new MemoryConnectionOptions { Engine = shared, Data = new List<Dictionary<string, Value>> { new() { ["id"] = 1 } } });
        var b = new MemoryConnection(new MemoryConnectionOptions { Engine = shared });
        await a.Open();
        await b.Open();
        Assert.Single(b.GetCollection());
    }

    sealed class Of(Func<IConnection> connection) : IDriver
    {
        public IConnection Connection(IReadOnlyDictionary<string, string?>? _) => connection();
        public ICommand Command(IConnection c) => c.CreateCommand();
        public ITransaction Transaction(IConnection c, IsolationLevel isolation = IsolationLevel.ReadCommitted) =>
            new MemoryTransaction((MemoryConnection)c, isolation);
        public IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> RowTypeConverters { get; } =
            new Dictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>();
    }
}
