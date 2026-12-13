namespace Datasources;

public sealed record CreateBulkCreateStoredProcedureStatement(
    string Name,
    string Table,
    IReadOnlyList<RoutineParameter> Columns,
    RoutineParameter Payload,
    string Key,
    string KeyType,
    bool ReturnsIds = true) : ICreateBulkCreateStoredProcedureStatement
{
    public string Accept(IStatementVisitor visitor) => visitor.Visit(this);
}
