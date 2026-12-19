using Datasources;

namespace Datasources.Postgres;

internal sealed class StringConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from switch
    {
        Value.Text(var text) => text,
        Value.Int(var n) => n.ToString(),
        Value.Guid(var guid) => guid.ToString("D"),
        Value.Decimal(var number) =>
            number.ToString("0.#############################", System.Globalization.CultureInfo.InvariantCulture),
        Value.DateTime => from.IsoDateTime(),
        _ => from
    };

    public override Value ReverseConvert(Value to) => Convert(to);
}
