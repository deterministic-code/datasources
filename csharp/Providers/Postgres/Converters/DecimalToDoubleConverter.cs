using Datasources;

namespace Datasources.Postgres;

internal sealed class DecimalToDoubleConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Decimal(var n)
        ? (double)n
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to double");

    public override Value ReverseConvert(Value to) => to;
}
