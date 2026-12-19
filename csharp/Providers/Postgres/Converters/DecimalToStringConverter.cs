using System.Globalization;
using Datasources;

namespace Datasources.Postgres;

internal sealed class DecimalToStringConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Decimal(var number)
        ? new Value.Text(number.ToString("0.#############################", CultureInfo.InvariantCulture))
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to string");

    public override Value ReverseConvert(Value to) => to;
}
