using Datasources;
using Datasources.Sqlite;
using Datasources.SqlSpecs;

namespace Datasources.Sqlite.Tests;

[Collection("DatasourceFactory")]
public class SqliteCommandIntegrationTests
{
    public SqliteCommandIntegrationTests()
    {
        DatasourceFactory.Reset();
        Environment.SetEnvironmentVariable("PROVIDER", "sqlite");
        Environment.SetEnvironmentVariable("DATASOURCE_URL", "sqlite:///:memory:");
        Environment.SetEnvironmentVariable("INSTALLED_PROVIDERS", "sqlite");
    }

    sealed class NameValue
    {
        public string name { get; set; } = "";
        public string value { get; set; } = "";
    }

    sealed class Item
    {
        public long id { get; set; }
        public string name { get; set; } = "";
    }

    sealed class FlagsRow
    {
        public bool enabled { get; set; }
        public long count { get; set; }
    }

    sealed class Stamp
    {
        public DateTime created { get; set; }
    }

    record User
    {
        public int id { get; set; }
        public string username { get; set; } = "";
        public string email { get; set; } = "";
        public string contact_name1 { get; set; } = "";
        public string contact_name2 { get; set; } = "";
        public List<Contact> contacts { get; set; } = [];

        public record Contact
        {
            public string name { get; set; } = "";
        }
    }

    [Fact]
    public async Task CreatePutsInsertedIdOnTheItem()
    {
        var conn = new SqliteConnection(new SqliteConnectionOptions { Filename = ":memory:" });
        await conn.Open();
        var command = new SqliteCommand(conn);
        await command.Execute(Native.N("CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT)"));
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
    public async Task CreateThenChildInsertUsesTheParentId()
    {
        var conn = new SqliteConnection(new SqliteConnectionOptions { Filename = ":memory:" });
        await conn.Open();
        var command = new SqliteCommand(conn);
        await command.Execute(Native.N(
            "CREATE TABLE contacts (id INTEGER PRIMARY KEY, name TEXT NOT NULL)\nGO\nCREATE TABLE addresses (id INTEGER PRIMARY KEY, contact_id INTEGER NOT NULL, line1 TEXT NOT NULL)"));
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

    [Fact]
    public async Task ReturnStatementSelectsScalar()
    {
        var conn = new SqliteConnection(new SqliteConnectionOptions { Filename = ":memory:" });
        await conn.Open();
        var command = new SqliteCommand(conn);
        var parameters = new[] { new Parameter("x", -3) };
        var response = await command.Execute(new ReturnStatement("abs", parameters), parameters);
        Assert.Equal(new Value.Int(3), response.Result);
    }

    [Fact]
    public async Task ReadsBooleanAsBoolAndLeavesInteger()
    {
        var ds = Datasource.Default;
        await using var connection = await ds.CreateConnection();
        await connection.Open();
        var command = connection.CreateCommand();
        await SchemaSpec.Apply(connection, "flags");
        command.Schema = SchemaOf.From<FlagsRow>();
        await command.Execute(Native.N("INSERT INTO flags (enabled, count) VALUES (1, 1)"));
        await using var reader = await command.ExecuteReader(Native.N("SELECT enabled, count, 1 AS one FROM flags"));
        Assert.True(await reader.Next());
        var row = reader.Current!;
        Assert.Equal(new Value.Bool(true), row["enabled"]);
        Assert.Equal(new Value.Int(1), row["count"]);
        Assert.Equal(new Value.Int(1), row["one"]);
    }

    [Fact]
    public async Task ReadsBooleanAsIntWhenSchemaIsMissing()
    {
        var ds = Datasource.Default;
        await using var connection = await ds.CreateConnection();
        await connection.Open();
        var command = connection.CreateCommand();
        await SchemaSpec.Apply(connection, "flags");
        await command.Execute(Native.N("INSERT INTO flags (enabled, count) VALUES (1, 1)"));
        await using var reader = await command.ExecuteReader(Native.N("SELECT enabled, count FROM flags"));
        Assert.True(await reader.Next());
        var row = reader.Current!;
        Assert.Equal(new Value.Int(1), row["enabled"]);
        Assert.Equal(new Value.Int(1), row["count"]);
    }

    [Fact]
    public async Task ReadsDatetimeTextWhenSchemaIsSet()
    {
        var ds = Datasource.Default;
        await using var connection = await ds.CreateConnection();
        await connection.Open();
        var command = connection.CreateCommand();
        await SchemaSpec.Apply(connection, "pipeline-users");
        command.Schema = SchemaOf.From<Stamp>();
        await command.Execute(
            Native.N("INSERT INTO users (id, uuid, name, is_enabled, created) VALUES (1, '11111111-1111-1111-1111-111111111111', 'ada', 1, '2001-01-01T00:00:00.000Z')"));
        await using var reader = await command.ExecuteReader(Native.N("SELECT created FROM users"));
        Assert.True(await reader.Next());
        Assert.True(reader.Current!["created"] is Value.DateTime);
    }

    [Fact]
    public async Task RunExecuteReaderOnASimpleList()
    {
        var ds = Datasource.Default;
        var command = await ds.CreateCommand();
        await SchemaSpec.Apply(command.Connection, "items");
        await command.Execute(Native.N("INSERT INTO items (id, name) VALUES (1, 'ada')"));
        await command.Execute(Native.N("INSERT INTO items (id, name) VALUES (2, 'grace')"));
        await command.Execute(Native.N("INSERT INTO items (id, name) VALUES (3, 'bea')"));
        await using var reader = await command.ExecuteReader("SELECT id, name FROM items");
        var rows = await reader.Read().ToListAsync();
        Assert.Equal(3, rows.Count);
        Assert.Equal(new Value.Int(1), rows[0]["id"]);
        Assert.Equal(new Value.Text("ada"), rows[0]["name"]);
        Assert.Equal(new Value.Int(2), rows[1]["id"]);
        Assert.Equal(new Value.Text("grace"), rows[1]["name"]);
        Assert.Equal(new Value.Int(3), rows[2]["id"]);
        Assert.Equal(new Value.Text("bea"), rows[2]["name"]);
    }

    [Fact]
    public async Task ReadAndApplyCaseMappings()
    {
        var ds = Datasource.Default;
        var command = await ds.CreateCommand();
        await SchemaSpec.Apply(command.Connection, "case-contacts");
        await command.Execute(Native.N("INSERT INTO contacts (user_id, first_name) VALUES (1, 'Ada')"));
        await using var reader = await command.ExecuteReader("SELECT user_id, first_name FROM contacts");
        var casing = new ChangeCasingMapper(Casing.Pascal, Casing.Snake);
        var mapped = await reader.Read().Select(source =>
            new Row(source.ToDictionary(cell => casing.ReverseMap(cell.Key), cell => cell.Value))).ToListAsync();
        Assert.Equal(new Value.Int(1), mapped[0]["UserId"]);
        Assert.Equal(new Value.Text("Ada"), mapped[0]["FirstName"]);
    }

    [Fact]
    public async Task ExecuteReaderThenApplyFlatToNestedMapper()
    {
        var ds = Datasource.Default;
        var command = await ds.CreateCommand();
        await SchemaSpec.Apply(command.Connection, "flat-users");
        await command.Execute(Native.N("INSERT INTO users (id, username, contact_name) VALUES (1, 'bobby', 'bob')"));
        await command.Execute(Native.N("INSERT INTO users (id, username, contact_name) VALUES (1, 'bobby', 'roberta')"));
        await using var reader = await command.ExecuteReader("SELECT id, username, contact_name FROM users");
        var rows = await reader.Read().ToListAsync();
        var mapper = new FlatToNestedMapper(new Datasources.TypeMap
        {
            Key = "id",
            Fields = new Dictionary<string, TypeMapField>
            {
                ["id"] = "id",
                ["username"] = "username",
                ["contacts"] = new TypeMapGroup
                {
                    Key = "contact_name",
                    Fields = new Dictionary<string, TypeMapField> { ["name"] = "contact_name" },
                },
            },
        });
        var nested = mapper.Map(rows);
        Assert.Equal(new MappedValue.Cell(new Value.Int(1)), Assert.Single(nested)["id"]);
        Assert.Equal(new MappedValue.Cell(new Value.Text("bobby")), nested[0]["username"]);
        Assert.Equal(new MappedValue.Cell(new Value.Text("bob")), ((MappedValue.Many)nested[0]["contacts"]).Items[0]["name"]);
        Assert.Equal(new MappedValue.Cell(new Value.Text("roberta")), ((MappedValue.Many)nested[0]["contacts"]).Items[1]["name"]);
    }

    [Fact]
    public async Task RunExecuteReaderAndReturnNameValues()
    {
        var ds = Datasource.Default;
        await using var connection = await ds.CreateConnection();
        await connection.Open();
        var command = connection.CreateCommand();
        await SchemaSpec.Apply(connection, "settings");
        await command.Execute(Native.N("INSERT INTO settings (name, value) VALUES ('theme', 'dark')"));
        await command.Execute(Native.N("INSERT INTO settings (name, value) VALUES ('lang', 'en')"));
        await command.Execute(Native.N("INSERT INTO settings (name, value) VALUES ('size', 'lg')"));
        await using var reader = await command.ExecuteReader("SELECT name, value FROM settings");
        var converter = new MetaDataRowTypeConverter<NameValue>();
        var items = await reader.Read().Select(row => converter.Convert(row)).ToListAsync();
        Assert.Equal("theme", items[0].name);
        Assert.Equal("dark", items[0].value);
        Assert.Equal("lang", items[1].name);
        Assert.Equal("en", items[1].value);
        Assert.Equal("size", items[2].name);
        Assert.Equal("lg", items[2].value);
    }

    [Fact]
    public async Task ExecuteInsertReadUpdateAndDelete()
    {
        var ds = Datasource.Default;
        await using var connection = await ds.CreateConnection();
        await connection.Open();
        var command = connection.CreateCommand();
        await SchemaSpec.Apply(connection, "items");
        await command.Execute(
            "INSERT INTO items (id, name) VALUES ($id, $name)",
            [new Parameter("id", 1), new Parameter("name", "a")]);
        var converter = new MetaDataRowTypeConverter<Item>();
        await using var createdReader = await command.ExecuteReader(
            "SELECT id, name FROM items WHERE id = $id",
            [new Parameter("id", 1)]);
        var created = await createdReader.Read().Select(row => converter.Convert(row)).ToListAsync();
        var response = await command.Execute(
            "UPDATE items SET name = $name WHERE id = $id",
            [new Parameter("id", 1), new Parameter("name", "A")]);
        await using var updatedReader = await command.ExecuteReader(
            "SELECT id, name FROM items WHERE id = $id",
            [new Parameter("id", 1)]);
        var updated = await updatedReader.Read().Select(row => converter.Convert(row)).ToListAsync();
        await command.Execute("DELETE FROM items WHERE id = $id", [new Parameter("id", 1)]);
        await using var goneReader = await command.ExecuteReader(
            "SELECT id, name FROM items WHERE id = $id",
            [new Parameter("id", 1)]);
        var gone = await goneReader.Read().Select(row => converter.Convert(row)).ToListAsync();
        Assert.Equal(1, created[0].id);
        Assert.Equal("a", created[0].name);
        Assert.Equal(1, response.RowsAffected);
        Assert.Equal(1, updated[0].id);
        Assert.Equal("A", updated[0].name);
        Assert.Empty(gone);
    }

    [Fact]
    public async Task ExecuteReaderMapsFlatContacts()
    {
        var ds = Datasource.Default;
        var command = await ds.CreateCommand();
        await SchemaSpec.Apply(command.Connection, "flat-contact-users");
        await command.Execute(Native.N(
            "INSERT INTO users (id, username, email, contact_name1, contact_name2) VALUES (1, 'bobby', 'bob@asdf.com', 'bob', 'roberta')"));
        await using var reader = await command.ExecuteReader(
            "SELECT contact_name1, contact_name2, email, id, username FROM users");
        var converter = new MetaDataRowTypeConverter<User>();
        TransformMapper<User, User> UserContactsMapper() =>
            new(
                row =>
                {
                    row.contacts =
                    [
                        new User.Contact { name = row.contact_name1 },
                        new User.Contact { name = row.contact_name2 }
                    ];
                    return row;
                },
                user =>
                {
                    user.contact_name1 = user.contacts.ElementAtOrDefault(0)?.name ?? "";
                    user.contact_name2 = user.contacts.ElementAtOrDefault(1)?.name ?? "";
                    return user;
                });
        var mapper = UserContactsMapper();
        var users = await reader.Read().Select(row => mapper.Map(converter.Convert(row))).ToListAsync();
        Assert.Equal("bobby", users[0].username);
        Assert.Equal("bob@asdf.com", users[0].email);
        Assert.Equal(["bob", "roberta"], users[0].contacts.Select(contact => contact.name));
    }

    [Fact]
    public async Task ReadMultipleResults()
    {
        var ds = Datasource.Default;
        var command = await ds.CreateCommand();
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

    [Fact]
    public async Task RebuildsATableAndKeepsIndexesTriggersAndViews()
    {
        var conn = new SqliteConnection(new SqliteConnectionOptions { Filename = ":memory:" });
        await conn.Open();
        var command = new SqliteCommand(conn);
        await command.Execute(Native.N("""
            PRAGMA foreign_keys = ON
            GO
            CREATE TABLE items (id INTEGER PRIMARY KEY, n TEXT)
            GO
            CREATE INDEX ix_items_n ON items(n)
            GO
            CREATE TRIGGER trg_items AFTER UPDATE ON items BEGIN SELECT 1; END
            GO
            INSERT INTO items (id, n) VALUES (1, '2')
            """));
        await command.Execute(new RebuildTableStatement(
            "items",
            new CreateTableStatement("items", [new Column("id", "INTEGER"), new Column("n", "INTEGER")]),
            [new RebuildColumn("id", "id"), new RebuildColumn("n", "n", "INTEGER")],
            [
                new CreateIndexStatement("ix_items_n", "items", ["n"]),
                new CreateTriggerStatement("items", "trg_items", "n", "id"),
            ]));
        await using var values = await command.ExecuteReader(Native.N("SELECT n FROM items"));
        Assert.True(await values.Next());
        Assert.Equal(new Value.Int(2), values.Current!["n"]);
        await using var indexes = await command.ExecuteReader(Native.N("SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = 'items'"));
        Assert.True(await indexes.Next());
        await using var triggers = await command.ExecuteReader(Native.N("SELECT name FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'items'"));
        Assert.True(await triggers.Next());
    }

    [Fact]
    public async Task RollsBackARebuildWhenForeignKeysFail()
    {
        var conn = new SqliteConnection(new SqliteConnectionOptions { Filename = ":memory:" });
        await conn.Open();
        var command = new SqliteCommand(conn);
        await command.Execute(Native.N("""
            CREATE TABLE parents (id INTEGER PRIMARY KEY)
            GO
            CREATE TABLE children (id INTEGER PRIMARY KEY, parent_id INTEGER)
            GO
            INSERT INTO children (id, parent_id) VALUES (1, 99)
            """));
        await Assert.ThrowsAsync<InvalidOperationException>(() => command.Execute(new RebuildTableStatement(
            "children",
            new CreateTableStatement(
                "children",
                [new Column("id", "INTEGER"), new Column("parent_id", "INTEGER")],
                [new ForeignKey("fk_children_parent", ["parent_id"], "parents", ["id"])]),
            [new RebuildColumn("id", "id"), new RebuildColumn("parent_id", "parent_id")])));
        await using var reader = await command.ExecuteReader(Native.N("SELECT parent_id FROM children"));
        Assert.True(await reader.Next());
        Assert.Equal(new Value.Int(99), reader.Current!["parent_id"]);
        await using var leftover = await command.ExecuteReader(Native.N("SELECT name FROM sqlite_master WHERE name LIKE 'children%'"));
        var names = new List<string>();
        while (await leftover.Next())
            names.Add(leftover.Current!["name"] is Value.Text text ? text.Item : "");
        Assert.Contains("children", names);
        Assert.DoesNotContain("children__new", names);
    }

    [Fact]
    public async Task RebuildsAReferencedTableWithRowsWhenForeignKeysStayOn()
    {
        var conn = new SqliteConnection(new SqliteConnectionOptions { Filename = ":memory:" });
        await conn.Open();
        var command = new SqliteCommand(conn);
        await command.Execute(Native.N("""
            PRAGMA foreign_keys = ON
            GO
            CREATE TABLE "parents" ("id" INTEGER PRIMARY KEY NOT NULL, "name" VARCHAR(128) NOT NULL)
            GO
            CREATE TABLE "children" ("id" INTEGER PRIMARY KEY NOT NULL, "parent_id" INTEGER NOT NULL,
              CONSTRAINT "children_parent_id_foreign_key" FOREIGN KEY ("parent_id") REFERENCES "parents" ("id"))
            GO
            INSERT INTO "parents" ("id", "name") VALUES (1, 'a')
            GO
            INSERT INTO "children" ("id", "parent_id") VALUES (1, 1)
            """));
        var rebuild = new RebuildTableStatement(
            "parents",
            new CreateTableStatement(
                "parents",
                [
                    new Column("id", "INTEGER", NotNull: new NotNull()),
                    new Column("name", "VARCHAR(512)", NotNull: new NotNull()),
                ],
                [new PrimaryKey("pk_parents", ["id"])]),
            [new RebuildColumn("id", "id"), new RebuildColumn("name", "name", "VARCHAR(512)")]);
        var sql = new StatementTextRenderer(t => new SqliteStatementRenderer(t)).Render(rebuild);
        await command.Execute(Native.N($"BEGIN\nGO\n{sql}\nGO\nCOMMIT"));
        await using var schema = await command.ExecuteReader(Native.N("SELECT sql FROM sqlite_master WHERE name = 'parents'"));
        Assert.True(await schema.Next());
        Assert.Contains("VARCHAR(512)", schema.Current!["sql"] is Value.Text text ? text.Item : "");
        await using var children = await command.ExecuteReader(Native.N("SELECT parent_id FROM children"));
        Assert.True(await children.Next());
        Assert.Equal(new Value.Int(1), children.Current!["parent_id"]);
        await command.Execute(Native.N("INSERT INTO parents (id, name) VALUES (2, 'b')"));
        await using var leftover = await command.ExecuteReader(Native.N("SELECT name FROM sqlite_master WHERE name LIKE 'parents%'"));
        var names = new List<string>();
        while (await leftover.Next())
            names.Add(leftover.Current!["name"] is Value.Text name ? name.Item : "");
        Assert.Contains("parents", names);
        Assert.DoesNotContain("parents__new", names);
    }

    [Fact]
    public async Task LogsAfterCommandRowsForASelect()
    {
        var ds = Datasource.Default;
        var command = await ds.CreateCommand();
        var lines = new List<string>();
        command.AddMiddleware(new ConsoleCommandMiddleware(lines.Add, () => DateTimeOffset.Parse("2026-09-22T00:00:00Z"), new Dictionary<string, string> { ["isVerbose"] = "true" }));
        await using var reader = await command.ExecuteReader(Native.N("SELECT 1 AS id"));
        Assert.True(await reader.Next());
        Assert.Contains(lines, line => line.Contains("[AfterCommand]-[{id: 1}]"));
    }

    [Fact]
    public async Task ExecuteRepeatsTheSameSql()
    {
        var ds = Datasource.Default;
        var command = await ds.CreateCommand();
        await SchemaSpec.Apply(command.Connection, "items");
        var first = await command.Execute(Native.N("INSERT INTO items (id, name) VALUES (1, 'ada')"));
        var second = await command.Execute(Native.N("INSERT INTO items (id, name) VALUES (2, 'bea')"));
        Assert.Equal(1, first.RowsAffected);
        Assert.Equal(1, second.RowsAffected);
        await using var reader = await command.ExecuteReader(Native.N("SELECT id, name FROM items ORDER BY id"));
        var rows = await reader.Read().ToListAsync();
        Assert.Equal(2, rows.Count);
        Assert.Equal(new Value.Text("ada"), rows[0]["name"]);
        Assert.Equal(new Value.Text("bea"), rows[1]["name"]);
    }

    [Fact]
    public async Task SharedSpecs()
    {
        var dialect = SqlSpec.Dialect.Load("sqlite", static statement =>
            new StatementTextRenderer(t => new SqliteStatementRenderer(t)).Render(statement));
        foreach (var path in Directory.GetFiles(SqlSpec.SpecsDir(), "*.yaml").Where(path => Path.GetFileName(path) != "schemas.yaml"))
            await SqlSpec.Run(path, dialect, target =>
            {
                var conn = new SqliteConnection(new SqliteConnectionOptions { Filename = target });
                return new SqlSpec.Session(conn, new SqliteCommand(conn));
            }, () => new SqliteCommand(new SqliteConnection()));
    }
}
