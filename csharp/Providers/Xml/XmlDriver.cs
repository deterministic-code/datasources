using Datasources;

namespace Datasources.Xml;

public sealed class XmlDriver : IDriver
{
    public IConnection Connection(IReadOnlyDictionary<string, string?>? options) => new XmlConnection(options);
    public ICommand Command(IConnection connection) => connection.CreateCommand();
    public ITransaction Transaction(IConnection connection, IsolationLevel isolation = IsolationLevel.ReadCommitted) =>
        new StubTransaction(connection.Provider, connection);
    public IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> RowTypeConverters { get; } =
        new Dictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>();
}
