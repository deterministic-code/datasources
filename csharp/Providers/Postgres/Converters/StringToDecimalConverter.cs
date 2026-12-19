using System.Globalization;
using Datasources;

namespace Datasources.Postgres;

internal sealed class StringToDecimalConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Text(var text)
        ? new Value.Decimal(decimal.Parse(text, NumberStyles.Number, CultureInfo.InvariantCulture))
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to decimal");

    public override Value ReverseConvert(Value to) => to;
}
