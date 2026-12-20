namespace Datasources;

public sealed class RowTypeConverter : TypeConverter<Row, Row>
{
    readonly IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> converters;
    readonly IReadOnlyDictionary<string, Type> destinations;
    readonly IReadOnlyDictionary<string, Type> reverseDestinations;
    string[]? lastKeys;
    Type[]? lastDestinations;
    bool lastReverse;

    public RowTypeConverter(
        IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> converters,
        IReadOnlyDictionary<string, Type> destinations)
    {
        this.converters = converters;
        this.destinations = destinations;
        reverseDestinations = ReverseDestinations(converters, destinations);
    }

    public static RowTypeConverter From(
        IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> converters,
        IReadOnlyDictionary<string, string> columns)
    {
        var destinations = new Dictionary<string, Type>();
        foreach (var (name, spec) in columns)
            destinations[name] = DestinationType(spec);
        return new(converters, destinations);
    }

    public static Type DestinationType(string spec)
    {
        var name = new DeterministicTypeMapper().ReverseMap(spec);
        return Of(name.Length > 0 ? name : spec);
    }

    public static Type Of(string name) => name switch
    {
        "string" or "String" => typeof(string),
        "Guid" => typeof(Guid),
        "Boolean" or "bool" => typeof(bool),
        "DateTime" => typeof(DateTime),
        "Decimal" or "decimal" => typeof(decimal),
        "Byte[]" or "byte[]" => typeof(byte[]),
        "Int16" => typeof(short),
        "UInt16" => typeof(ushort),
        "Int32" or "integer" => typeof(int),
        "UInt32" => typeof(uint),
        "Int64" or "long" or "biginteger" => typeof(long),
        "UInt64" => typeof(ulong),
        "double" or "float" => typeof(double),
        _ => typeof(void)
    };

    public override Row Convert(Row from) => Apply(from, reverse: false);

    public override Row ReverseConvert(Row to) => Apply(to, reverse: true);

    internal Row ConvertNamed(Row row, string[] names, bool identity)
    {
        if (identity && converters.Count == 0) return row;
        var dests = converters.Count == 0 ? null : DestinationsFor(names, reverse: false);
        var converted = new Row();
        var index = 0;
        foreach (var (_, value) in row)
        {
            converted[names[index]] = dests is null ? value : Cell(dests[index], value);
            index++;
        }
        return converted;
    }

    Row Apply(Row row, bool reverse)
    {
        if (converters.Count == 0) return row;
        var dests = DestinationsFor(row, reverse);
        var index = 0;
        var converted = new Row();
        foreach (var (key, value) in row)
        {
            converted[key] = Cell(dests[index++], value);
        }
        return converted;
    }

    Value Cell(Type dest, Value value)
    {
        var src = SourceType(value);
        return src is not null && converters.TryGetValue((src, dest), out var converter)
            ? converter.Convert(value)
            : value;
    }

    static Type? SourceType(Value value) => value switch
    {
        Value.Null => null,
        Value.Bool => typeof(bool),
        Value.Int => typeof(long),
        Value.Float => typeof(double),
        Value.Text => typeof(string),
        Value.DateTime => typeof(DateTime),
        Value.Guid => typeof(Guid),
        Value.Decimal => typeof(decimal),
        Value.Binary => typeof(byte[]),
        _ => null
    };

    Type[] DestinationsFor(Row row, bool reverse)
    {
        if (lastKeys is { } keys && lastDestinations is { } dests && keys.Length == row.Count && lastReverse == reverse
            && SameKeys(row, keys))
            return dests;
        var names = new string[row.Count];
        var at = 0;
        foreach (var (key, _) in row) names[at++] = key;
        return DestinationsFor(names, reverse);
    }

    Type[] DestinationsFor(string[] names, bool reverse)
    {
        if (lastKeys is { } keys && lastDestinations is { } dests && lastReverse == reverse
            && keys.Length == names.Length && keys.AsSpan().SequenceEqual(names))
            return dests;
        var bound = reverse ? reverseDestinations : destinations;
        var types = new Type[names.Length];
        for (var at = 0; at < names.Length; at++)
            types[at] = Destination(names[at], bound);
        lastKeys = names;
        lastDestinations = types;
        lastReverse = reverse;
        return types;
    }

    static bool SameKeys(Row row, string[] keys)
    {
        var index = 0;
        foreach (var (key, _) in row)
        {
            if (index == keys.Length || keys[index] != key) return false;
            index++;
        }
        return index == keys.Length;
    }

    static Type Destination(string key, IReadOnlyDictionary<string, Type> bound)
    {
        if (bound.TryGetValue(key, out var dest)) return dest;
        Type? found = null;
        var length = 0;
        foreach (var (name, type) in bound)
        {
            if (name.Length <= length || key.Length <= name.Length) continue;
            if (!key.EndsWith(name, StringComparison.Ordinal) || !char.IsUpper(key[0])) continue;
            found = type;
            length = name.Length;
        }
        return found ?? typeof(void);
    }

    static Dictionary<string, Type> ReverseDestinations(
        IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> converters,
        IReadOnlyDictionary<string, Type> destinations)
    {
        var reverse = new Dictionary<string, Type>();
        foreach (var (name, dest) in destinations)
            reverse[name] = WriteDestination(converters, dest);
        return reverse;
    }

    static Type WriteDestination(
        IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> converters,
        Type dest)
    {
        Type? write = null;
        foreach (var (source, destination) in converters.Keys)
        {
            if (source != dest || !converters.ContainsKey((destination, dest))) continue;
            if (write is not null && write != destination) return dest;
            write = destination;
        }
        return write ?? dest;
    }
}
