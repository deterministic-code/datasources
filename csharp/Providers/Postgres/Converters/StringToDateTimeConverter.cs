using System.Globalization;
using Datasources;

namespace Datasources.Postgres;

internal sealed class StringToDateTimeConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Text(var text)
        ? new Value.DateTime(DateTime.SpecifyKind(
            DateTime.Parse(text, CultureInfo.InvariantCulture,
                DateTimeStyles.AdjustToUniversal | DateTimeStyles.AssumeUniversal),
            DateTimeKind.Utc))
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to DateTime");

    public override Value ReverseConvert(Value to) => to;
}
