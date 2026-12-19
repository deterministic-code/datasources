using Datasources;

namespace Datasources.Postgres;

internal sealed class GuidToStringConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Guid(var guid)
        ? new Value.Text(guid.ToString("D"))
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to string");

    public override Value ReverseConvert(Value to) => to;
}
