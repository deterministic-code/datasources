using Datasources;

namespace Datasources.Mysql;

internal sealed class MysqlInsertStatementTextRenderer : InsertStatementTextRenderer
{
    public override string Render(InsertStatement statement)
    {
        var sql = base.Render(statement);
        return string.IsNullOrEmpty(statement.Returning) ? sql : $"{sql}\nGO\nSELECT LAST_INSERT_ID() AS {statement.Returning}";
    }

    protected override string Quote(string name) => MysqlDriver.Quote(name);
    protected override string Parameter(string name) => MysqlDriver.Parameter(name);
}

internal sealed class MysqlUpdateStatementTextRenderer(StatementTextRenderer text) : UpdateStatementTextRenderer(text)
{
    protected override string Quote(string name) => MysqlDriver.Quote(name);
    protected override string Parameter(string name) => MysqlDriver.Parameter(name);
}

internal sealed class MysqlDeleteStatementTextRenderer(StatementTextRenderer text) : DeleteStatementTextRenderer(text)
{
    protected override string Quote(string name) => MysqlDriver.Quote(name);
}

internal sealed class MysqlSelectStatementTextRenderer(StatementTextRenderer text) : SelectStatementTextRenderer(text)
{
    protected override string Quote(string name) => MysqlDriver.Quote(name);
}

internal sealed class MysqlBulkInsertStatementTextRenderer : BulkInsertStatementTextRenderer
{
    protected override string Quote(string name) => MysqlDriver.Quote(name);
    protected override string Parameter(string name) => MysqlDriver.Parameter(name);
}

internal sealed class MysqlBulkDeleteStatementTextRenderer : BulkDeleteStatementTextRenderer
{
    protected override string Quote(string name) => MysqlDriver.Quote(name);
    protected override string Parameter(string name) => MysqlDriver.Parameter(name);
}

internal sealed class MysqlExpressionRenderer(StatementTextRenderer text) : ExpressionRenderer(text)
{
    protected override string Quote(string name) => MysqlDriver.Quote(name);
    protected override string Parameter(string name) => MysqlDriver.Parameter(ParameterName(name));
}
