using Datasources;

namespace Datasources.Postgres;

internal sealed class DecimalToIntConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Decimal(var n)
        ? new Value.Int(StringToIntConverter.Integer(n))
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to int");

    public override Value ReverseConvert(Value to) => to;
}
