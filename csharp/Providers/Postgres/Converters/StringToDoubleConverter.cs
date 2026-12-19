using System.Globalization;
using Datasources;

namespace Datasources.Postgres;

internal sealed class StringToDoubleConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from)
    {
        if (from is not Value.Text(var text))
            throw new DatasourceException($"Cannot convert {from.GetType().Name} to double");
        var number = double.Parse(text, NumberStyles.Float, CultureInfo.InvariantCulture);
        if (!double.IsFinite(number))
            throw new DatasourceException($"Cannot convert {from.GetType().Name} to double");
        return number;
    }

    public override Value ReverseConvert(Value to) => to;
}
