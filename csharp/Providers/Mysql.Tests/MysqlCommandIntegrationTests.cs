using Datasources;
using Datasources.CodeGenerators;
using Datasources.Mysql;
using Datasources.SqlSpecs;
using MySqlConnector;

namespace Datasources.Mysql.Tests;

public class MysqlCommandIntegrationTests
{
    sealed class Item
    {
        public long id { get; set; }
        public string name { get; set; } = "";
    }

    sealed class ContactRow
    {
        public long id { get; set; }
        public string name { get; set; } = "";
    }

    sealed class AddressRow
    {
        public long id { get; set; }
        public long contactId { get; set; }
        public string line1 { get; set; } = "";
    }

    [Fact]
    public async Task CreatePutsInsertedIdOnTheItem()
    {
        var url = Environment.GetEnvironmentVariable("MYSQL_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var conn = new MysqlConnection(new MysqlConnectionOptions { Url = isolated.Url });
            await conn.Open();
            var command = new MysqlCommand(conn);
            await command.Execute(Native.N("CREATE TABLE items (id INTEGER PRIMARY KEY AUTO_INCREMENT, name TEXT)"));
            var native = await command.Execute(Native.N("INSERT INTO items (name) VALUES ('ada')"));
            Assert.Equal(Value.Null.Instance, native.Result);
            var fields = new Parameter[] { new("name", "bea") };
            var inserted = await command.Execute(new InsertStatement("items", fields) { Returning = "id" }, fields);
            Assert.NotEqual(Value.Null.Instance, inserted.Result);
            Assert.Equal(new Value.Int(2), inserted.Result);
            var repo = new CRUDRepository<Item>(conn, new CRUDRepositoryOptions<Item>
            {
                Ids = ["id"],
                Entity = "items",
            });
            var created = await repo.Create(new Item { name = "cee" });
            Assert.True(created.id > 0);
            var next = await repo.Create(new Item { name = "dee" });
            Assert.True(next.id > created.id);
        }
        finally
        {
            await isolated.Cleanup();
        }
    }

    [Fact]
    public async Task BatchCreateReadsInsertedIdsAcrossGo()
    {
        var url = Environment.GetEnvironmentVariable("MYSQL_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var conn = new MysqlConnection(new MysqlConnectionOptions { Url = isolated.Url });
            await conn.Open();
            var command = new MysqlCommand(conn);
            await command.Execute(Native.N("CREATE TABLE items (id INTEGER PRIMARY KEY AUTO_INCREMENT, name TEXT)"));
            var repo = new BulkCRUDRepository<Item>(
                conn,
                new CRUDRepositoryOptions<Item> { Ids = ["id"], Entity = "items" },
                new BatchCommandIBulkWriteStrategy<Item>());
            var items = new[] { new Item { name = "ada" }, new Item { name = "bea" } };
            await repo.Create(items);
            Assert.True(items[0].id > 0);
            Assert.Equal(items[0].id + 1, items[1].id);
        }
        finally
        {
            await isolated.Cleanup();
        }
    }

    [Fact]
    public async Task CreateThenChildInsertUsesTheParentId()
    {
        var url = Environment.GetEnvironmentVariable("MYSQL_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var conn = new MysqlConnection(new MysqlConnectionOptions { Url = isolated.Url });
            await conn.Open();
            var command = new MysqlCommand(conn);
            await command.Execute(Native.N(
                "CREATE TABLE contacts (id INTEGER PRIMARY KEY AUTO_INCREMENT, name TEXT NOT NULL)\nGO\nCREATE TABLE addresses (id INTEGER PRIMARY KEY AUTO_INCREMENT, contact_id INTEGER NOT NULL, line1 TEXT NOT NULL)"));
            var contacts = new CRUDRepository<ContactRow>(conn, new CRUDRepositoryOptions<ContactRow>
            {
                Ids = ["id"],
                Entity = "contacts",
                CreateProperties = ["name"],
            });
            var addresses = new CRUDRepository<AddressRow>(conn, new CRUDRepositoryOptions<AddressRow>
            {
                Ids = ["id"],
                Entity = "addresses",
                CreateProperties = ["contactId", "line1"],
                PropertyMappings = new DictionaryMapper<string>(new Dictionary<string, string> { ["contactId"] = "contact_id" }),
            });
            var created = await contacts.Create(new ContactRow { name = "ada" });
            await addresses.Create(new AddressRow { contactId = created.id, line1 = "12 Engine" });
            await using var reader = await command.ExecuteReader(Native.N("SELECT contact_id FROM addresses"));
            Assert.True(await reader.Next());
            Assert.Equal(new Value.Int(created.id), reader.Current!["contact_id"]);
        }
        finally
        {
            await isolated.Cleanup();
        }
    }

    [Fact]
    public async Task ExecuteReaderEnumeratesResultSets()
    {
        var url = Environment.GetEnvironmentVariable("MYSQL_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var conn = new MysqlConnection(new MysqlConnectionOptions { Url = isolated.Url });
            await conn.Open();
            var command = new MysqlCommand(conn);
            await using var reader = await command.ExecuteReader(Native.N("SELECT 1 AS id\nGO\nSELECT 2 AS id"));
            var first = new List<Row>();
            while (await reader.Next())
                first.Add(reader.Current!);
            var moved = await reader.NextResult();
            var second = new List<Row>();
            while (await reader.Next())
                second.Add(reader.Current!);
            var again = await reader.NextResult();
            Assert.True(moved);
            Assert.False(again);
            Assert.Equal(new Value.Int(1), first[0]["id"]);
            Assert.Equal(new Value.Int(2), second[0]["id"]);
        }
        finally
        {
            await isolated.Cleanup();
        }
    }

    [Fact]
    public async Task ReturnAndOutputParameters()
    {
        var url = Environment.GetEnvironmentVariable("MYSQL_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var conn = new MysqlConnection(new MysqlConnectionOptions
            {
                Url = isolated.Url,
            });
            await conn.Open();
            var command = new MysqlCommand(conn);
            await FillOutputParameter(command);
            await CallProcedureReturnsTwoResults(command);
            await command.Execute(Native.N("""
                CREATE FUNCTION add_one(n INT) RETURNS INT DETERMINISTIC
                RETURN n + 1
                """));
            var n = new Parameter("n", 4);
            var ret = await command.Execute(new ReturnStatement("add_one", [n]), [n]);
            Assert.Equal(new Value.Int(5), ret.Result);
        }
        finally
        {
            await isolated.Cleanup();
        }
    }

    [Fact]
    public async Task AppliesFittedNamesFromGeneratedMigrations()
    {
        var url = Environment.GetEnvironmentVariable("MYSQL_URL");
        if (string.IsNullOrEmpty(url)) return;
        RegisterSqlGenerate.Register();
        const string entity = "game_journey_setting_category_preference_option_value";
        var entries = GenerateSql.Of(new Dictionary<string, string>
        {
            ["types.yaml"] = $$"""
                types:
                  - category_type:
                      tags: [datasource_type]
                      fields:
                        - id:
                            type: integer
                            is_id: true
                  - {{entity}}:
                      tags: [datasource_type]
                      fields:
                        - id:
                            type: integer
                            is_id: true
                        - created:
                            type: datetime
                        - updated:
                            type: datetime
                        - category_type_id:
                            type: integer
                            references: category_type.id
                        - external_reference_code:
                            type: string
                """,
            ["datasource.yaml"] = $$"""
                includes:
                  - types:
                      filter: tag == "datasource_type"
                types:
                  - {{entity}}:
                      indexes:
                        - category_type_id:
                            fields:
                              - category_type_id
                """,
        }, new Dictionary<string, string>(), ["mysql"]);
        var up = entries.Single(e => e.Filename.EndsWith("mysql/migrations/0001_initial_up.sql")).Content;
        var down = entries.Single(e => e.Filename.EndsWith("mysql/migrations/0001_initial_down.sql")).Content;
        var isolated = await Isolate(url);
        try
        {
            var conn = new MysqlConnection(new MysqlConnectionOptions { Url = isolated.Url });
            await conn.Open();
            var command = new MysqlCommand(conn);
            await RunBatches(command, up);
            await using var reader = await command.ExecuteReader(Native.N("""
                SELECT CHAR_LENGTH(INDEX_NAME) AS n FROM information_schema.STATISTICS WHERE TABLE_SCHEMA = DATABASE()
                UNION ALL
                SELECT CHAR_LENGTH(CONSTRAINT_NAME) FROM information_schema.TABLE_CONSTRAINTS WHERE TABLE_SCHEMA = DATABASE()
                UNION ALL
                SELECT CHAR_LENGTH(TRIGGER_NAME) FROM information_schema.TRIGGERS WHERE TRIGGER_SCHEMA = DATABASE()
                """));
            while (await reader.Next())
            {
                var n = reader.Current!["n"];
                var length = n switch
                {
                    Value.Int i => i.Item,
                    Value.Decimal d => (long)d.Item,
                    _ => throw new InvalidOperationException(n.ToString()),
                };
                Assert.True(length <= 64, n.ToString());
            }
            await RunBatches(command, down);
        }
        finally
        {
            await isolated.Cleanup();
        }
    }

    static async Task RunBatches(ICommand command, string sql)
    {
        foreach (var batch in sql.Split("\nGO\n", StringSplitOptions.None))
        {
            var text = batch.Trim();
            if (text.Length > 0) await command.Execute(Native.N(text));
        }
    }

    sealed class WardRow
    {
        public long region_id { get; set; }
        public long ward_id { get; set; }
        public string name { get; set; } = "";
    }

    [Fact]
    public async Task UpdateBindsACompositeKeyOnce()
    {
        var url = Environment.GetEnvironmentVariable("MYSQL_URL");
        if (string.IsNullOrEmpty(url)) return;
        var isolated = await Isolate(url);
        try
        {
            var conn = new MysqlConnection(new MysqlConnectionOptions { Url = isolated.Url });
            await conn.Open();
            var command = new MysqlCommand(conn);
            await command.Execute(Native.N(
                "CREATE TABLE wards (region_id INT NOT NULL, ward_id INT NOT NULL, name TEXT NOT NULL, PRIMARY KEY (region_id, ward_id))"));
            var repo = new CRUDRepository<WardRow>(conn, new CRUDRepositoryOptions<WardRow>
            {
                Ids = ["region_id", "ward_id"],
                Entity = "wards",
            });
            await repo.Create(new WardRow { region_id = 1, ward_id = 1, name = "north" });
            await repo.Update(new WardRow { region_id = 1, ward_id = 1, name = "south" });
            var loaded = await repo.ReadSingleById(new Row { ["region_id"] = 1L, ["ward_id"] = 1L });
            Assert.Equal("south", loaded!.name);
        }
        finally
        {
            await isolated.Cleanup();
        }
    }

    [Fact]
    public async Task SharedSpecs()
    {
        var url = Environment.GetEnvironmentVariable("MYSQL_URL");
        if (string.IsNullOrEmpty(url)) return;
        var dialect = SqlSpec.Dialect.Load("mysql", static statement =>
            new StatementTextRenderer(t => new MysqlStatementRenderer(t)).Render(statement));
        foreach (var path in Directory.GetFiles(SqlSpec.SpecsDir(), "*.yaml").Where(path => Path.GetFileName(path) != "schemas.yaml"))
        {
            var isolated = await Isolate(url);
            try
            {
                await SqlSpec.Run(path, dialect, _ =>
                {
                    var conn = new MysqlConnection(new MysqlConnectionOptions
                    {
                        Url = isolated.Url,
                    });
                    return new SqlSpec.Session(conn, new MysqlCommand(conn));
                }, () => new MysqlCommand(new MysqlConnection()));
            }
            finally
            {
                await isolated.Cleanup();
            }
        }
    }

    static async Task FillOutputParameter(ICommand command)
    {
        await command.Execute(Native.N("""
            CREATE PROCEDURE bump(IN start_n INT, OUT result INT)
            BEGIN
              SET result = start_n + 1;
            END
            """));
        var start = new Parameter("start_n", 4);
        var result = new Parameter("result", ParameterDirection.Output);
        var call = await command.Execute(new ExecuteStoredProcedureStatement("bump", [start, result]), [start, result]);
        Assert.Equal(new Value.Int(5), call.Parameters![1].Value);
    }

    static async Task CallProcedureReturnsTwoResults(ICommand command)
    {
        await command.Execute(Native.N("""
            CREATE PROCEDURE two_ids()
            BEGIN
              SELECT 1 AS id;
              SELECT 2 AS id;
            END
            """));
        await using var reader = await command.ExecuteReader(new ExecuteStoredProcedureStatement("two_ids", []));
        var first = new List<Row>();
        while (await reader.Next())
            first.Add(reader.Current!);
        var moved = await reader.NextResult();
        var second = new List<Row>();
        while (await reader.Next())
            second.Add(reader.Current!);
        var again = await reader.NextResult();
        Assert.True(moved);
        Assert.False(again);
        Assert.Equal(new Value.Int(1), first[0]["id"]);
        Assert.Equal(new Value.Int(2), second[0]["id"]);
    }

    static async Task<(string Url, Func<Task> Cleanup)> Isolate(string baseUrl)
    {
        var name = $"ds_{Guid.NewGuid():N}"[..18];
        await using (var admin = new MySqlConnection(MysqlConnectionString.ToConnectionString(baseUrl)))
        {
            await admin.OpenAsync();
            await using var create = admin.CreateCommand();
            create.CommandText = $"CREATE DATABASE `{name}`";
            await create.ExecuteNonQueryAsync();
        }
        var isolated = ReplaceDatabase(baseUrl, name);
        return (isolated, async () =>
        {
            await using var drop = new MySqlConnection(MysqlConnectionString.ToConnectionString(baseUrl));
            await drop.OpenAsync();
            await using var cmd = drop.CreateCommand();
            cmd.CommandText = $"DROP DATABASE `{name}`";
            await cmd.ExecuteNonQueryAsync();
        });
    }

    static string ReplaceDatabase(string url, string name)
    {
        if (!url.StartsWith("mysql://", StringComparison.OrdinalIgnoreCase))
            return $"{url};Database={name}";
        var uri = new Uri(url);
        var builder = new UriBuilder(uri) { Path = name };
        return builder.Uri.ToString();
    }
}
