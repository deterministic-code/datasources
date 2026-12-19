using Datasources;

namespace Datasources.Memory;

public sealed class MemoryDriver : IDriver
{
    public IConnection Connection(IReadOnlyDictionary<string, string?>? options) => new MemoryConnection(options);
    public ICommand Command(IConnection connection) => connection.CreateCommand();
    public ITransaction Transaction(IConnection connection, IsolationLevel isolation = IsolationLevel.ReadCommitted) =>
        new MemoryTransaction((MemoryConnection)connection, isolation);
    public IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> RowTypeConverters { get; } =
        new Dictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>();
}
