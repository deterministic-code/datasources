namespace Datasources;

public sealed record Literal(Value Value, bool Inline = false) : IExpression;
