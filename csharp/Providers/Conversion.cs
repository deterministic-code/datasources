using System.Globalization;
using Xunit;

namespace Datasources;

public readonly record struct Conversion(string Type, object? From, object? To)
{
    public string Text =>
        From as string ?? throw new ArgumentException(From?.GetType().FullName);

    public object? Map(Func<string, string> names, Func<SpecField, string> fields) =>
        From switch
        {
            SpecField field => fields(field),
            string text => names(text),
            _ => throw new ArgumentException(From?.GetType().FullName),
        };

    public void Assert(Func<object?> act)
    {
        if (To is Type type)
        {
            Xunit.Assert.Throws(type, act);
            return;
        }
        Equal(To, act());
    }

    public static void Equal(object? expected, object? actual)
    {
        if (TryDecimal(expected, out var left) && TryDecimal(actual, out var right))
        {
            Xunit.Assert.Equal(left, right);
            return;
        }
        Xunit.Assert.Equal(Unwrap(expected), Unwrap(actual));
    }

    static object? Unwrap(object? value) => value is Value cell ? cell.ToObject() : value;

    static bool TryDecimal(object? value, out decimal number)
    {
        switch (Unwrap(value))
        {
            case long integer:
                number = integer;
                return true;
            case int integer:
                number = integer;
                return true;
            case decimal exact:
                number = exact;
                return true;
            case double floating:
                number = Convert.ToDecimal(floating, CultureInfo.InvariantCulture);
                return true;
            case float floating:
                number = Convert.ToDecimal(floating, CultureInfo.InvariantCulture);
                return true;
            case string raw
                when decimal.TryParse(raw, NumberStyles.Float, CultureInfo.InvariantCulture, out var parsed):
                number = parsed;
                return true;
            default:
                number = 0;
                return false;
        }
    }

    public static void Types(
        IEnumerable<Conversion> rows,
        Func<string, string> names,
        Func<SpecField, string> fields)
    {
        foreach (var row in rows)
            row.Assert(() => row.Map(names, fields));
    }

    public static void ReverseTypes(IMapping<string, string> types, IEnumerable<Conversion> rows)
    {
        foreach (var row in rows)
            row.Assert(() => types.ReverseConvert(row.Text));
    }

    public static void Defaults(IDefaultValueConverter defaults, IEnumerable<Conversion> rows, bool reverse = false)
    {
        foreach (var row in rows)
            row.Assert(() =>
                reverse
                    ? defaults.ReverseConvert(row.Type, row.Text)
                    : defaults.Convert(row.Type, row.Text));
    }

    public static void Cells(
        IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> converters,
        IEnumerable<Conversion> rows,
        bool reverse = false)
    {
        foreach (var row in rows)
            row.Assert(() =>
            {
                var cell = Value.From(row.From);
                var source = cell.ToObject()?.GetType() ?? typeof(void);
                var destination = RowTypeConverter.DestinationType(row.Type);
                destination = reverse ? source : destination;
                return converters.TryGetValue((source, destination), out var converter)
                    ? converter.Convert(cell).ToObject()
                    : cell.ToObject();
            });
    }
}
