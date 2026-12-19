using Datasources;

namespace Datasources.Postgres;

internal sealed class DecimalToLongConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Decimal(var n)
        ? new Value.Int(StringToIntConverter.Integer(n))
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to long");

    public override Value ReverseConvert(Value to) => to;
}
