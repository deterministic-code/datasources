using Datasources;

namespace Datasources.Postgres;

internal sealed class StringToLongConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Text(var text)
        ? new Value.Int(StringToIntConverter.Integer(text))
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to long");

    public override Value ReverseConvert(Value to) => to;
}
