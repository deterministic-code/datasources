using System.Text;
using Datasources;

namespace Datasources.Postgres;

internal sealed class BinaryToGuidConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from)
    {
        if (from is not Value.Binary(var bytes))
            throw new DatasourceException($"Cannot convert {from.GetType().Name} to Guid");
        return new Value.Guid(bytes.Length == 16 ? new Guid(bytes) : Guid.Parse(Encoding.UTF8.GetString(bytes)));
    }

    public override Value ReverseConvert(Value to) => to;
}
