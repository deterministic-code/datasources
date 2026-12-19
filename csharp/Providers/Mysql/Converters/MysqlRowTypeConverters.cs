using Datasources;

namespace Datasources.Mysql;

internal static class MysqlRowTypeConverters
{
    public static readonly IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> All = Catalog();

    static IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>> Catalog() =>
        new Dictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>
        {
            [(typeof(string), typeof(Guid))] = new StringToGuidConverter(),
            [(typeof(byte[]), typeof(Guid))] = new BinaryToGuidConverter(),
            [(typeof(Guid), typeof(string))] = new GuidToStringConverter(),
            [(typeof(long), typeof(bool))] = new LongToBoolConverter(),
            [(typeof(bool), typeof(long))] = new BoolToLongConverter(),
            [(typeof(string), typeof(DateTime))] = new StringToDateTimeConverter(),
            [(typeof(DateTime), typeof(string))] = new DateTimeToStringConverter(),
            [(typeof(string), typeof(string))] = new IsoTextToMysqlStampConverter(),
            [(typeof(long), typeof(decimal))] = new LongToDecimalConverter(),
            [(typeof(double), typeof(decimal))] = new DoubleToDecimalConverter(),
            [(typeof(string), typeof(decimal))] = new StringToDecimalConverter(),
            [(typeof(decimal), typeof(string))] = new DecimalToStringConverter(),
            [(typeof(long), typeof(double))] = new LongToDoubleConverter(),
            [(typeof(decimal), typeof(double))] = new DecimalToDoubleConverter(),
            [(typeof(string), typeof(double))] = new StringToDoubleConverter(),
            [(typeof(long), typeof(string))] = new LongToStringConverter(),
            [(typeof(string), typeof(byte[]))] = new StringToBinaryConverter(),
            [(typeof(string), typeof(int))] = new StringToIntConverter(),
            [(typeof(double), typeof(int))] = new DoubleToIntConverter(),
            [(typeof(decimal), typeof(int))] = new DecimalToIntConverter(),
            [(typeof(string), typeof(long))] = new StringToLongConverter(),
            [(typeof(double), typeof(long))] = new DoubleToLongConverter(),
            [(typeof(decimal), typeof(long))] = new DecimalToLongConverter(),
        };

    public static Value Reverse(Value value) => value switch
    {
        Value.Bool => Pair(typeof(bool), typeof(long), value),
        Value.DateTime => Pair(typeof(DateTime), typeof(string), value),
        Value.Text => Pair(typeof(string), typeof(string), value),
        Value.Guid => Pair(typeof(Guid), typeof(string), value),
        Value.Decimal => Pair(typeof(decimal), typeof(string), value),
        _ => value
    };

    static Value Pair(Type source, Type destination, Value value) =>
        All.TryGetValue((source, destination), out var converter) ? converter.Convert(value) : value;
}
