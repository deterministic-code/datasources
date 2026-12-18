namespace Datasources;

public sealed class RowTypeConverter : TypeConverter<Row, Row>
{
    readonly IReadOnlyDictionary<string, TypeConverter<Value, Value>> fields;
    string[]? lastKeys;
    TypeConverter<Value, Value>?[]? lastConverters;

    public RowTypeConverter(IReadOnlyDictionary<string, TypeConverter<Value, Value>> fields) =>
        this.fields = fields;

    public static RowTypeConverter From(
        IReadOnlyDictionary<string, TypeConverter<Value, Value>> converters,
        IReadOnlyDictionary<string, string> columns)
    {
        var fields = new Dictionary<string, TypeConverter<Value, Value>>();
        foreach (var (name, type) in columns)
            if (FieldConverter(converters, type) is { } converter)
                fields[name] = converter;
        return new(fields);
    }

    static TypeConverter<Value, Value>? FieldConverter(
        IReadOnlyDictionary<string, TypeConverter<Value, Value>> converters,
        string type)
    {
        var mapped = new DeterministicTypeMapper().Map(type);
        var key = mapped.Length > 0 ? mapped : type;
        return converters.TryGetValue(key, out var converter) ? converter : null;
    }

    public override Row Convert(Row from) => Apply(from, reverse: false);

    public override Row ReverseConvert(Row to) => Apply(to, reverse: true);

    Row Apply(Row row, bool reverse)
    {
        var converters = ConvertersFor(row);
        var index = 0;
        var converted = new Row();
        foreach (var (key, value) in row)
        {
            var converter = converters[index++];
            converted[key] = converter is null
                ? value
                : reverse ? converter.ReverseConvert(value) : converter.Convert(value);
        }
        return converted;
    }

    TypeConverter<Value, Value>?[] ConvertersFor(Row row)
    {
        if (lastKeys is { } keys && lastConverters is { } converters && keys.Length == row.Count)
        {
            var index = 0;
            var same = true;
            foreach (var (key, _) in row)
            {
                if (index == keys.Length || keys[index] != key)
                {
                    same = false;
                    break;
                }
                index++;
            }
            if (same && index == keys.Length) return converters;
        }
        var names = new string[row.Count];
        var bound = new TypeConverter<Value, Value>?[row.Count];
        var at = 0;
        foreach (var (key, _) in row)
        {
            names[at] = key;
            bound[at] = fields.TryGetValue(key, out var converter) ? converter : null;
            at++;
        }
        lastKeys = names;
        lastConverters = bound;
        return bound;
    }
}
