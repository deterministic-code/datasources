using System.Text;
using Datasources;

namespace Datasources.Postgres;

internal sealed class UuidConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from switch
    {
        Value.Guid(var guid) => guid,
        Value.Text(var text) when System.Guid.TryParse(text, out var guid) => guid,
        Value.Binary(var bytes) when bytes.Length == 16 => new System.Guid(bytes),
        Value.Binary(var bytes) when System.Guid.TryParse(Encoding.UTF8.GetString(bytes), out var guid) => guid,
        _ => from
    };

    public override Value ReverseConvert(Value to) => to switch
    {
        Value.Guid(var guid) => Text(guid),
        Value.Text(var text) when System.Guid.TryParse(text, out var guid) => Text(guid),
        Value.Binary(var bytes) when bytes.Length == 16 => Text(new System.Guid(bytes)),
        Value.Binary(var bytes) when System.Guid.TryParse(Encoding.UTF8.GetString(bytes), out var guid) => Text(guid),
        _ => to
    };

    static Value Text(System.Guid guid) => new Value.Text(guid.ToString("D"));
}
