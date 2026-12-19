using Datasources;

namespace Datasources.Postgres;

internal sealed class DoubleToIntConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Float(var n)
        ? new Value.Int(StringToIntConverter.Integer((decimal)n))
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to int");

    public override Value ReverseConvert(Value to) => to;
}
