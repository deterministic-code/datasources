using Datasources;

namespace Datasources.Postgres;

internal sealed class DoubleToDecimalConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Float(var n) && !double.IsNaN(n) && !double.IsInfinity(n)
        ? new Value.Decimal((decimal)n)
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to decimal");

    public override Value ReverseConvert(Value to) => to;
}
