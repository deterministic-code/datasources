using System.Globalization;
using Datasources;

namespace Datasources.Postgres;

internal sealed class DecimalConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from switch
    {
        Value.Int(var n) => (decimal)n,
        Value.Float(var n) when !double.IsNaN(n) && !double.IsInfinity(n) => (decimal)n,
        Value.Decimal(var n) => n,
        Value.Text(var text) when decimal.TryParse(
            text, NumberStyles.Number, CultureInfo.InvariantCulture, out var number) =>
            number,
        _ => from
    };

    public override Value ReverseConvert(Value to) => to switch
    {
        Value.Int(var n) => Text(n),
        Value.Float(var n) when !double.IsNaN(n) && !double.IsInfinity(n) => Text((decimal)n),
        Value.Decimal(var n) => Text(n),
        Value.Text(var text) when decimal.TryParse(
            text, NumberStyles.Number, CultureInfo.InvariantCulture, out var number) =>
            Text(number),
        _ => to
    };

    static Value Text(decimal number) =>
        new Value.Text(number.ToString("0.#############################", CultureInfo.InvariantCulture));
}
