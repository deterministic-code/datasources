using Datasources;

namespace Datasources.Postgres;

internal sealed class BoolToLongConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Bool(var flag)
        ? flag ? 1L : 0L
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to long");

    public override Value ReverseConvert(Value to) => to;
}
