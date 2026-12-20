using System.Text;
using Datasources;

namespace Datasources.Sqlite;

internal sealed class StringToBinaryConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from)
    {
        if (from is not Value.Text(var text))
            throw new DatasourceException($"Cannot convert {from.GetType().Name} to byte[]");
        try
        {
            return new Value.Binary(System.Convert.FromBase64String(text));
        }
        catch (FormatException)
        {
            return new Value.Binary(Encoding.Latin1.GetBytes(text));
        }
    }

    public override Value ReverseConvert(Value to) => to;
}
