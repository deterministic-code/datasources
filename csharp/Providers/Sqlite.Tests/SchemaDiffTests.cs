using Datasources;
using Datasources.CodeGenerators;

namespace Datasources.Sqlite.Tests;

public class SchemaDiffTests
{
    const string TypesYaml = """
        types:
          - user:
              tags: [datasource_type]
              inherits: set
              fields:
                - email:
                    type: string
        """;

    static (IReadOnlyList<SqlTable> Tables, StatementNaming Naming) Snap(string yaml)
    {
        var spec = SpecParser.Parse(new Dictionary<string, string> { ["types.yaml"] = yaml });
        var types = SqlSchema.From(spec);
        var naming = PackCasing.Of(new Dictionary<string, string>()).Naming;
        return (SqlSchema.BuildLive(types, naming), naming);
    }

    [Fact]
    public void CreatesAnAddedTableAndDropsARemovedTable()
    {
        var (tables, naming) = Snap(TypesYaml);
        var empty = Array.Empty<SqlTable>();
        Assert.Contains(SchemaDiff.Of("sqlite", empty, naming, tables, naming), statement => statement is CreateTableStatement);
        Assert.Contains(SchemaDiff.Of("sqlite", tables, naming, empty, naming), statement => statement is DropTableStatement);
    }

    [Fact]
    public void RebuildsASqliteTableWhenAForeignKeyTargetChanges()
    {
        var before = Snap("""
            types:
              - user:
                  tags: [datasource_type]
                  inherits: set
                  fields: []
              - order:
                  tags: [datasource_type]
                  inherits: set
                  fields:
                    - user_id:
                        type: integer
                        references: user.id
            """);
        var after = Snap("""
            types:
              - account:
                  tags: [datasource_type]
                  inherits: set
                  fields: []
              - order:
                  tags: [datasource_type]
                  inherits: set
                  fields:
                    - user_id:
                        type: integer
                        references: account.id
            """);
        var renderer = new StatementTextRenderer(t => new SqliteStatementRenderer(t));
        var sql = SchemaDiff.Of("sqlite", before.Tables, before.Naming, after.Tables, after.Naming)
            .Select(statement => renderer.Render(statement))
            .ToList();
        Assert.Contains(sql, item => item.Contains("INSERT INTO") && item.Contains("orders__new"));
        Assert.Contains(sql, item => item.Contains("accounts"));
    }

    [Fact]
    public void RebuildsASqliteAuditTableTriggerWhenAForeignKeyTargetChanges()
    {
        var before = Snap("""
            types:
              - user:
                  tags: [datasource_type]
                  inherits: set
                  fields: []
              - order:
                  tags: [datasource_type]
                  inherits: set
                  fields:
                    - created:
                        type: datetime
                    - updated:
                        type: datetime
                    - user_id:
                        type: integer
                        references: user.id
            """);
        var after = Snap("""
            types:
              - account:
                  tags: [datasource_type]
                  inherits: set
                  fields: []
              - order:
                  tags: [datasource_type]
                  inherits: set
                  fields:
                    - created:
                        type: datetime
                    - updated:
                        type: datetime
                    - user_id:
                        type: integer
                        references: account.id
            """);
        var renderer = new StatementTextRenderer(t => new SqliteStatementRenderer(t));
        var sql = SchemaDiff.Of("sqlite", before.Tables, before.Naming, after.Tables, after.Naming)
            .Select(statement => renderer.Render(statement))
            .ToList();
        Assert.Contains(sql, item => item.Contains("INSERT INTO") && item.Contains("orders__new"));
        Assert.Contains(sql, item => item.Contains("CREATE TRIGGER"));
    }

    [Fact]
    public void KeepsAPhysicalTableWhenTheTypeIsRenamedViaMapping()
    {
        var before = Snap("""
            types:
              - user:
                  tags: [datasource_type]
                  inherits: set
                  fields:
                    - email:
                        type: string
            """);
        var after = Snap(
            """
            types:
              - user_base:
                  tags: [datasource_type]
                  inherits: set
                  fields:
                    - email:
                        type: string
            """,
            """
            types:
              - user_base:
                  mapping: user
            """);
        Assert.Empty(SchemaDiff.Of("sqlite", before.Tables, before.Naming, after.Tables, after.Naming));
    }

    [Fact]
    public void RebuildsASqliteTableWhenAStringColumnSizeChanges()
    {
        var before = Snap("""
            types:
              - user:
                  tags: [datasource_type]
                  inherits: set
                  fields:
                    - name:
                        type: string
                        size: 128
            """);
        var after = Snap("""
            types:
              - user:
                  tags: [datasource_type]
                  inherits: set
                  fields:
                    - name:
                        type: string
                        size: 512
            """);
        var statements = SchemaDiff.Of("sqlite", before.Tables, before.Naming, after.Tables, after.Naming);
        Assert.Contains(statements, statement => statement is RebuildTableStatement);
        Assert.DoesNotContain(statements, statement => statement is AlterTableStatement);
        var sql = statements.Select(statement => new StatementTextRenderer(t => new SqliteStatementRenderer(t)).Render(statement)).ToList();
        Assert.Contains(sql, item => item.Contains("VARCHAR(512)") && item.Contains("users__new"));
    }

    [Fact]
    public void RebuildsASqliteTableWhenAColumnTypeChanges()
    {
        var before = Snap("""
            types:
              - user:
                  tags: [datasource_type]
                  inherits: set
                  fields:
                    - age:
                        type: integer
            """);
        var after = Snap("""
            types:
              - user:
                  tags: [datasource_type]
                  inherits: set
                  fields:
                    - age:
                        type: string
            """);
        var statements = SchemaDiff.Of("sqlite", before.Tables, before.Naming, after.Tables, after.Naming);
        Assert.Contains(statements, statement => statement is RebuildTableStatement);
        Assert.DoesNotContain(statements, statement => statement is AlterTableStatement);
        var sql = statements.Select(statement => new StatementTextRenderer(t => new SqliteStatementRenderer(t)).Render(statement)).ToList();
        Assert.Contains(sql, item => item.Contains("users__new") && item.Contains("CAST"));
    }

    static (IReadOnlyList<SqlTable> Tables, StatementNaming Naming) Snap(string typesYaml, string datasourceYaml)
    {
        var spec = SpecParser.Parse(new Dictionary<string, string>
        {
            ["types.yaml"] = typesYaml,
            ["datasource.yaml"] = datasourceYaml,
        });
        var types = SqlSchema.From(spec);
        var naming = PackCasing.Of(new Dictionary<string, string>()).Naming;
        return (SqlSchema.BuildLive(types, naming), naming);
    }
}
