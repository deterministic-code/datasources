using System.Collections;
using System.Collections.Concurrent;
using System.Reflection;

namespace Datasources;

public sealed class MetaDataRowTypeConverter<T> : TypeConverter<T, Row> where T : new()
{
    public Dictionary<string, TypeConverter<Value, Value>> Fields { get; set; } = [];
    public Schema? Schema { get; set; }
    public HashSet<string> References { get; } = [];
    public IMapper<string, string> ReferenceColumns { get; set; } = new IdentityMapper<string>();
    public bool ShouldCoerceId { get; set; }
    public IReadOnlyList<string> Ids { get; set; } = [];

    public MetaDataRowTypeConverter(IReadOnlyDictionary<string, TypeConverter<Value, Value>>? fields = null)
    {
        if (fields is not null)
            Fields = new(fields);
    }

    public override T Convert(Row from)
    {
        var target = new T();
        if (target is IDictionary<string, Value> dict)
        {
            foreach (var (key, value) in from)
                dict[key] = Converted(key, value, reverse: false);
            return target;
        }
        foreach (var (key, value) in from)
        {
            var prop = PropertyOf(typeof(T), key);
            if (prop is null || !prop.CanRead || !prop.CanWrite || prop.GetIndexParameters().Length > 0) continue;
            if (References.Contains(prop.Name))
            {
                SetReferenceId(target, prop, Converted(key, value, reverse: false), Ids);
                continue;
            }
            if (Skip(prop)) continue;
            Assign(prop, target, Converted(key, value, reverse: false).ToObject(), Schema);
        }
        return target;
    }

    public override Row ReverseConvert(T to) => to switch
    {
        IDictionary<string, Value> dict => new(dict.Select(pair =>
            KeyValuePair.Create(pair.Key, Converted(pair.Key, pair.Value, reverse: true)))),
        _ => new(Props(typeof(T)).SelectMany(prop => Cells(to, prop)))
    };

    IEnumerable<KeyValuePair<string, Value>> Cells(T source, PropertyInfo prop)
    {
        if (References.Contains(prop.Name))
        {
            if (ReferenceId(prop.GetValue(source), Ids) is { } id)
                yield return new(ReferenceColumns.Map(prop.Name), Converted(prop.Name, id, reverse: true));
            yield break;
        }
        if (Skip(prop)) yield break;
        yield return prop.GetValue(source) is { } raw
            ? new(prop.Name, Converted(prop.Name, Value.From(raw), reverse: true))
            : new(prop.Name, Value.Null.Instance);
    }

    bool Skip(PropertyInfo prop)
    {
        var type = Nullable.GetUnderlyingType(prop.PropertyType) ?? prop.PropertyType;
        return type != typeof(string) && type != typeof(byte[])
            && !(type.IsValueType && !typeof(IEnumerable).IsAssignableFrom(type));
    }

    void SetReferenceId(T target, PropertyInfo prop, Value cell, IReadOnlyList<string> ids)
    {
        if (cell.ToObject() is not { } raw) return;
        var type = Nullable.GetUnderlyingType(prop.PropertyType) ?? prop.PropertyType;
        var current = prop.GetValue(target) ?? Activator.CreateInstance(type);
        if (current is null) return;
        var id = ids.Select(type.GetProperty).FirstOrDefault(found => found is not null)
            ?? type.GetProperty("Id") ?? type.GetProperty("id");
        if (id is null) return;
        Assign(id, current, raw, Schema);
        prop.SetValue(target, current);
    }

    static Value? ReferenceId(object? value, IReadOnlyList<string> ids)
    {
        if (value is null) return null;
        var id = ids.Select(value.GetType().GetProperty).FirstOrDefault(found => found is not null)
            ?? value.GetType().GetProperty("Id") ?? value.GetType().GetProperty("id");
        return id?.GetValue(value) is { } raw ? Value.From(raw) : null;
    }

    void Assign(PropertyInfo prop, object target, object? raw, Schema? schema)
    {
        var underlying = Nullable.GetUnderlyingType(prop.PropertyType);
        var type = underlying ?? prop.PropertyType;
        switch (raw)
        {
            case null:
                prop.SetValue(target, null);
                break;
            case { } boxed when type.IsInstanceOfType(boxed):
                prop.SetValue(target, boxed);
                break;
            case long n when Integer(type, n) is { } number:
                prop.SetValue(target, number);
                break;
            case { } boxed when schema is null || Spec(schema, prop.Name) is not null:
                throw new DatasourceException($"Cannot assign {boxed.GetType().Name} to \"{prop.Name}\"");
        }
    }

    Value Converted(string key, Value value, bool reverse) =>
        Converter(key) switch
        {
            null => value,
            var converter when reverse => converter.ReverseConvert(value),
            var converter => converter.Convert(value)
        };

    TypeConverter<Value, Value>? Converter(string key) =>
        Fields.TryGetValue(key, out var field) ? field : null;

    internal static object? Integer(Type type, long n)
    {
        try
        {
            return type switch
            {
                _ when type == typeof(int) => checked((int)n),
                _ when type == typeof(uint) => checked((uint)n),
                _ when type == typeof(short) => checked((short)n),
                _ when type == typeof(ushort) => checked((ushort)n),
                _ when type == typeof(byte) => checked((byte)n),
                _ when type == typeof(sbyte) => checked((sbyte)n),
                _ when type == typeof(ulong) => checked((ulong)n),
                _ => null,
            };
        }
        catch (OverflowException)
        {
            return null;
        }
    }

    static string? Spec(Schema schema, string name)
    {
        if (schema.Types.TryGetValue(name, out var type)) return type;
        foreach (var (key, spec) in schema.Types)
            if (key.Equals(name, StringComparison.OrdinalIgnoreCase)) return spec;
        return null;
    }

    static readonly ConcurrentDictionary<(Type Type, string Name), PropertyInfo?> Properties = [];
    static readonly ConcurrentDictionary<Type, PropertyInfo[]> TypeProps = [];

    static PropertyInfo? PropertyOf(Type type, string name) =>
        Properties.GetOrAdd((type, name), static key =>
            key.Type.GetProperty(key.Name)
            ?? key.Type.GetProperty(key.Name, BindingFlags.Public | BindingFlags.Instance | BindingFlags.IgnoreCase));

    static PropertyInfo[] Props(Type type) =>
        TypeProps.GetOrAdd(type, static key =>
            typeof(IDictionary).IsAssignableFrom(key)
                ? []
                : [.. key.GetProperties(BindingFlags.Public | BindingFlags.Instance)
                    .Where(prop => prop.CanRead && prop.GetIndexParameters().Length == 0)]);
}
