using System.Globalization;
using Datasources;

namespace Datasources.Mysql;

internal sealed class DateTimeToStringConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.DateTime
        ? new Value.Text(Stamp(from.IsoDateTime()))
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to string");

    public override Value ReverseConvert(Value to) => to;

    internal static string Stamp(string iso) =>
        DateTime.Parse(iso, CultureInfo.InvariantCulture, DateTimeStyles.AdjustToUniversal | DateTimeStyles.AssumeUniversal)
            .ToUniversalTime()
            .ToString("yyyy-MM-dd HH:mm:ss.fff", CultureInfo.InvariantCulture);
}
