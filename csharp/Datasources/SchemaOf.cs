using System.Collections;
using System.Reflection;

namespace Datasources;

public static class SchemaOf
{
    public static Schema From<T>() => From(typeof(T));

    public static Schema From(Type type) => new(Columns(type, []));

    static Dictionary<string, SchemaColumn> Columns(Type type, HashSet<Type> seen)
    {
        if (!seen.Add(type) || typeof(IDictionary).IsAssignableFrom(type))
            return [];
        var mapper = new DeterministicTypeMapper();
        var columns = new Dictionary<string, SchemaColumn>();
        foreach (var prop in type.GetProperties(BindingFlags.Public | BindingFlags.Instance))
        {
            if (!prop.CanRead || prop.GetIndexParameters().Length > 0) continue;
            var kind = Nullable.GetUnderlyingType(prop.PropertyType) ?? prop.PropertyType;
            var mapped = mapper.Map(kind.Name);
            if (mapped.Length > 0)
            {
                columns.TryAdd(prop.Name, new SchemaColumn(mapped, Nullable.GetUnderlyingType(prop.PropertyType) != null));
                continue;
            }
            if (Nested(kind) is not { } nested) continue;
            foreach (var pair in Columns(nested, seen))
                columns.TryAdd(pair.Key, pair.Value);
        }
        return columns;
    }

    static Type? Nested(Type kind)
    {
        if (kind == typeof(string) || kind == typeof(byte[])) return null;
        if (kind.IsGenericType && kind.GetGenericTypeDefinition() == typeof(List<>))
            return kind.GetGenericArguments()[0];
        if (kind.IsArray) return kind.GetElementType();
        return kind.IsClass && !typeof(IEnumerable).IsAssignableFrom(kind) ? kind : null;
    }
}
