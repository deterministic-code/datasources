using Datasources;

namespace Datasources.Postgres;

internal sealed class LongToStringConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Int(var n)
        ? n.ToString()
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to string");

    public override Value ReverseConvert(Value to) => to;
}
