using Datasources;

namespace Datasources.Postgres;

internal sealed class PostgresDropTableStatementRenderer : DropTableStatementTextRenderer
{
    protected override string Quote(string name) => PostgresDriver.Quote(name);
}

internal sealed class PostgresCreateIndexStatementRenderer : CreateIndexStatementTextRenderer
{
    public override string Render(CreateIndexStatement statement) =>
        $"CREATE {(statement.Unique ? "UNIQUE " : "")}INDEX {Quote(PostgresIdentifier.Fit(statement.Name))} ON {Quote(statement.Table)} ({string.Join(", ", statement.Columns.Select(Quote))})";

    protected override string Quote(string name) => PostgresDriver.Quote(name);
}

internal sealed class PostgresDropIndexStatementRenderer : DropIndexStatementTextRenderer
{
    public override string Render(DropIndexStatement statement) =>
        $"DROP INDEX IF EXISTS {Quote(PostgresIdentifier.Fit(statement.Name))}";

    protected override string Quote(string name) => PostgresDriver.Quote(name);
}
