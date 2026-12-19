using Datasources;

namespace Datasources.Postgres;

internal sealed class LongToBoolConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from is Value.Int(var n)
        ? n != 0
        : throw new DatasourceException($"Cannot convert {from.GetType().Name} to bool");

    public override Value ReverseConvert(Value to) => to;
}
