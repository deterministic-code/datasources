using Datasources;

namespace Datasources.Postgres;

internal sealed class DateTimeToStringConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.DateTime
        ? new Value.Text(from.IsoDateTime())
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to string");

    public override Value ReverseConvert(Value to) => to;
}
