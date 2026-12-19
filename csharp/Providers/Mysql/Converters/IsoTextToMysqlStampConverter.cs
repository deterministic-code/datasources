using System.Globalization;
using Datasources;

namespace Datasources.Mysql;

internal sealed class IsoTextToMysqlStampConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from)
    {
        if (from is not Value.Text(var text))
            throw new DatasourceException($"Cannot convert {from.GetType().Name} to string");
        return text.Contains('T') && DateTime.TryParse(
            text, CultureInfo.InvariantCulture,
            DateTimeStyles.AdjustToUniversal | DateTimeStyles.AssumeUniversal, out _)
            ? new Value.Text(DateTimeToStringConverter.Stamp(text))
            : from;
    }

    public override Value ReverseConvert(Value to) => to;
}
