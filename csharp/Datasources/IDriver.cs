namespace Datasources;

public interface IDriver
{
    IConnection Connection(IReadOnlyDictionary<string, string?>? options);
    ICommand Command(IConnection connection);
    ITransaction Transaction(IConnection connection, IsolationLevel isolation = IsolationLevel.ReadCommitted);
    IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> RowTypeConverters { get; }
    string ColumnType(string name) => name;
    IMapping<string, string>? TypeConverter => null;
    IDefaultValueConverter DefaultValueConverter => EmptyDefaultValueConverter.Instance;
    StatementTextRenderer? StatementRenderer => null;
    Information? Information => null;
}
