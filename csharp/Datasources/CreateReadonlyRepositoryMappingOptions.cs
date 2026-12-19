namespace Datasources;

public static class CreateReadonlyRepositoryMappingOptions
{
    public static ReadonlyRepositoryMappingOptions<T> FromType<T>(
        IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>? types = null)
        where T : new() =>
        FromType<T>(typeof(T), types);

    public static ReadonlyRepositoryMappingOptions<T> FromType<T>(
        Type type,
        IReadOnlyDictionary<(Type Source, Type Destination), TypeConverter<Value, Value>>? types = null)
        where T : new() =>
        new()
        {
            Entity = type.Name,
            RowTypeConverters = types
        };
}
