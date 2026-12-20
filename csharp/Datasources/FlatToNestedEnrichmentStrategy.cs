using System.Collections;
using System.Reflection;

namespace Datasources;

public sealed class FlatToNestedEnrichmentStrategy<T> : DefaultReadonlyEnrichmentStrategy<T>
    where T : new()
{
    readonly IReadonlyRepository<T> parent;
    readonly IMapper<IEnumerable<Row>, IReadOnlyList<T>>? mapper;

    public FlatToNestedEnrichmentStrategy(IReadonlyRepository<T> parent) => this.parent = parent;

    public FlatToNestedEnrichmentStrategy(
        IReadonlyRepository<T> parent,
        IMapper<IEnumerable<Row>, IReadOnlyList<T>> mapper)
    {
        this.parent = parent;
        this.mapper = mapper;
    }

    public override async Task Apply<TRelated>(
        IReadonlyRepository<TRelated> via,
        Enrichment enrichment,
        IList<T> parents,
        IReadOnlyList<Row?>? sources = null)
    {
        var keys = DistinctKeys(parents, sources, enrichment);
        if (keys.Count == 0) return;
        var nested = Join(via, enrichment, keys);
        var collapse = mapper is { } custom
            ? (IReadonlyEnrichmentStrategy<T>)new MapJoinRows(custom)
            : new NestedToObjectEnrichmentStrategy<T>(nested.Map);
        var loaded = new List<T>();
        await foreach (var item in parent.Read(
            nested.Select,
            null,
            new ReadonlyRepositoryMappingOptions<T>
            {
                Enrich = EnrichmentSelection.None,
                Enrichment = collapse,
            }))
            loaded.Add(item);
        Assign(enrichment, parents, sources, loaded);
    }

    NestedSelectStatement Join<TRelated>(
        IReadonlyRepository<TRelated> via,
        Enrichment enrichment,
        IReadOnlyList<Value> keys)
    {
        var parentName = parent.Type.Name;
        var relatedName = via.Type.Name;
        var related = WithJoin(Columns(via.Type, via.Schema), enrichment);
        var childKey = ChildKey(via, enrichment, related);
        var list = enrichment.Type is EnrichmentPropertyType.List or EnrichmentPropertyType.Dictionary;
        return new NestedSelectBuilder().Build(
            new NestedSelectType
            {
                Name = parentName,
                Key = enrichment.SourceProperty,
                Properties = Columns(parent.Type, parent.Schema),
                Relations =
                [
                    new NestedSelectRelation
                    {
                        Name = enrichment.DestinationProperty,
                        Kind = enrichment.Type is EnrichmentPropertyType.Dictionary
                            ? NestedSelectRelationKind.Dictionary
                            : list ? NestedSelectRelationKind.List : NestedSelectRelationKind.Object,
                        From = enrichment.SourceProperty,
                        To = enrichment.RelatedKey,
                        Value = enrichment.RelatedProperty,
                        Target = new NestedSelectType
                        {
                            Name = relatedName,
                            Key = childKey,
                            Properties = related,
                        },
                    },
                ],
            },
            new NestedSelectBuilderOptions
            {
                Where = new Where(new Operator.In($"{parentName}.{enrichment.SourceProperty}", keys)),
            });
    }

    void Assign(Enrichment enrichment, IList<T> parents, IReadOnlyList<Row?>? sources, List<T> loaded)
    {
        var byKey = new Dictionary<string, T>();
        foreach (var item in loaded)
        {
            var key = MatchKey(item, enrichment, null);
            if (key is not null) byKey.TryAdd(key, item);
        }
        for (var i = 0; i < parents.Count; i++)
        {
            var key = MatchKey(parents[i], enrichment, At(sources, i));
            if (key is null) continue;
            if (byKey.TryGetValue(key, out var nested))
            {
                Set(parents[i], enrichment.DestinationProperty, Get(nested, enrichment.DestinationProperty));
                continue;
            }
            if (enrichment.Type is EnrichmentPropertyType.List
                && typeof(T).GetProperty(enrichment.DestinationProperty) is { PropertyType: var type })
                Set(parents[i], enrichment.DestinationProperty, Activator.CreateInstance(type));
        }
    }

    static string ChildKey<TRelated>(
        IReadonlyRepository<TRelated> via,
        Enrichment enrichment,
        IReadOnlyList<string> related)
    {
        if (enrichment.Type is EnrichmentPropertyType.Dictionary && enrichment.DictionaryKey is { } dictionary)
            return dictionary;
        var fromSchema = Identity.Ids(via.Schema).FirstOrDefault(related.Contains);
        if (fromSchema is not null) return fromSchema;
        return via is ICRUDRepository<TRelated> crud
            ? crud.Ids.FirstOrDefault(related.Contains) ?? enrichment.RelatedKey
            : enrichment.RelatedKey;
    }

    static IReadOnlyList<string> WithJoin(IReadOnlyList<string> related, Enrichment enrichment)
    {
        var names = related.ToList();
        void Add(string? name)
        {
            if (name is { Length: > 0 } && !names.Contains(name)) names.Add(name);
        }
        Add(enrichment.RelatedKey);
        if (enrichment.Type is EnrichmentPropertyType.Dictionary)
        {
            Add(enrichment.DictionaryKey);
            Add(enrichment.RelatedProperty);
        }
        return names;
    }

    static IReadOnlyList<string> Columns(Type type, Schema schema) =>
        schema.Columns.Count > 0
            ? [.. schema.Columns.Keys]
            : [.. type.GetProperties(BindingFlags.Public | BindingFlags.Instance)
                .Where(prop => prop.CanRead && prop.GetIndexParameters().Length == 0 && Scalar(prop.PropertyType))
                .Select(prop => prop.Name)];

    static bool Scalar(Type type) =>
        (Nullable.GetUnderlyingType(type) ?? type) is { } kind
        && (kind == typeof(string) || kind == typeof(byte[])
            || kind.IsValueType && !typeof(IEnumerable).IsAssignableFrom(kind));

    sealed class MapJoinRows(IMapper<IEnumerable<Row>, IReadOnlyList<T>> mapper)
        : DefaultReadonlyEnrichmentStrategy<T>
    {
        public override Task Apply<TRelated>(
            IReadonlyRepository<TRelated> via,
            Enrichment enrichment,
            IList<T> parents,
            IReadOnlyList<Row?>? sources = null)
        {
            parents.Clear();
            foreach (var item in mapper.Map(sources?.OfType<Row>() ?? []))
                parents.Add(item);
            return Task.CompletedTask;
        }
    }
}
