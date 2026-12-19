using System.Collections;
using System.Collections.Concurrent;
using System.Reflection;

namespace Datasources;

public sealed class MetaDataRowTypeConverter<T> : TypeConverter<T, Row> where T : new()
{
    public Dictionary<string, TypeConverter<Value, Value>> Fields { get; set; } = [];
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
        var schema = SchemaOf.From<T>();
        foreach (var (key, value) in from)
        {
            var prop = PropertyOf(typeof(T), key);
            if (prop is null || !prop.CanWrite || prop.GetIndexParameters().Length > 0) continue;
            if (References.Contains(prop.Name))
            {
                SetReferenceId(target, prop, Converted(key, value, reverse: false), Ids);
                continue;
            }
            var spec = Spec(schema, prop.Name);
            var underlying = Nullable.GetUnderlyingType(prop.PropertyType);
            var type = underlying ?? prop.PropertyType;
            if (spec is null && type != typeof(string)) continue;
            var raw = Converted(key, value, reverse: false).ToObject();
            switch (raw)
            {
                case null when underlying is not null || !type.IsValueType:
                    prop.SetValue(target, null);
                    break;
                case { } boxed when type.IsInstanceOfType(boxed):
                    prop.SetValue(target, boxed);
                    break;
            }
        }
        return target;
    }

    public override Row ReverseConvert(T to) => to switch
    {
        IDictionary<string, Value> dict => new(dict.Select(pair =>
            KeyValuePair.Create(pair.Key, Converted(pair.Key, pair.Value, reverse: true)))),
        _ => new(Props(typeof(T)).SelectMany(prop => Cells(to, prop, SchemaOf.From<T>())))
    };

    IEnumerable<KeyValuePair<string, Value>> Cells(T source, PropertyInfo prop, Schema schema)
    {
        if (References.Contains(prop.Name))
        {
            if (ReferenceId(prop.GetValue(source), Ids) is { } id)
                yield return new(ReferenceColumns.Map(prop.Name), Converted(prop.Name, id, reverse: true));
            yield break;
        }
        var type = Nullable.GetUnderlyingType(prop.PropertyType) ?? prop.PropertyType;
        if (Spec(schema, prop.Name) is null && type != typeof(string)) yield break;
        yield return prop.GetValue(source) is { } raw
            ? new(prop.Name, Converted(prop.Name, Value.From(raw), reverse: true))
            : new(prop.Name, Value.Null.Instance);
    }

    static void SetReferenceId(T target, PropertyInfo prop, Value cell, IReadOnlyList<string> ids)
    {
        if (cell.ToObject() is not { } raw) return;
        var type = Nullable.GetUnderlyingType(prop.PropertyType) ?? prop.PropertyType;
        var current = prop.GetValue(target) ?? Activator.CreateInstance(type);
        if (current is null) return;
        var id = ids.Select(type.GetProperty).FirstOrDefault(found => found is not null)
            ?? type.GetProperty("Id") ?? type.GetProperty("id");
        if (id is null) return;
        var idType = Nullable.GetUnderlyingType(id.PropertyType) ?? id.PropertyType;
        if (!idType.IsInstanceOfType(raw)) return;
        id.SetValue(current, raw);
        prop.SetValue(target, current);
    }

    static Value? ReferenceId(object? value, IReadOnlyList<string> ids)
    {
        if (value is null) return null;
        var id = ids.Select(value.GetType().GetProperty).FirstOrDefault(found => found is not null)
            ?? value.GetType().GetProperty("Id") ?? value.GetType().GetProperty("id");
        return id?.GetValue(value) is { } raw ? Value.From(raw) : null;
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
