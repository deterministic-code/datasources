using System.Globalization;
using Datasources;

namespace Datasources.Postgres;

internal sealed class StringToIntConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Text(var text)
        ? new Value.Int(Integer(text))
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to int");

    public override Value ReverseConvert(Value to) => to;

    internal static long Integer(decimal number)
    {
        if (number != decimal.Truncate(number)) throw new FormatException();
        return (long)number;
    }

    internal static long Integer(string text) =>
        Integer(decimal.Parse(text, NumberStyles.Number, CultureInfo.InvariantCulture));
}
