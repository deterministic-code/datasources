using Datasources;

namespace Datasources.Postgres;

internal sealed class LongToDecimalConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Int(var n)
        ? new Value.Decimal(n)
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to decimal");

    public override Value ReverseConvert(Value to) => to;
}
