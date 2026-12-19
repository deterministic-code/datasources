namespace Datasources;

public sealed class MockDriver : IDriver
{
    public IConnection Connection(IReadOnlyDictionary<string, string?>? options) => new MockConnection();
    public ICommand Command(IConnection connection) => new MockCommand(connection);
    public ITransaction Transaction(IConnection connection, IsolationLevel isolation = IsolationLevel.ReadCommitted) =>
        new MockTransaction(connection) { Isolation = isolation };
    public IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> RowTypeConverters { get; } =
        new Dictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>();
}
