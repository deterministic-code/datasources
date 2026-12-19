using Datasources;

namespace Datasources.Postgres;

internal sealed class StringToGuidConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Text(var text)
        ? new Value.Guid(Guid.Parse(text))
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to Guid");

    public override Value ReverseConvert(Value to) => to;
}
