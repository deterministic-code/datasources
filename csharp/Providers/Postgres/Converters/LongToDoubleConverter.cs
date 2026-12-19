using Datasources;

namespace Datasources.Postgres;

internal sealed class LongToDoubleConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Int(var n)
        ? (double)n
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to double");

    public override Value ReverseConvert(Value to) => to;
}
