namespace Datasources;

public sealed class DefaultUpdateEnrichmentStrategy<T> : UpdateEnrichmentStrategy<T>
{
    public override async Task UpdateChildren<TChild>(ICRUDRepository<TChild> writer, Enrichment enrichment, T parent) =>
        await UpdateChildrenWith(writer, enrichment, parent, await DeleteEnrichmentStrategy<T>.Load(writer, enrichment, parent));

    /// <summary><see cref="UpdateChildren{TChild}"/> for a parent whose current children were already loaded.</summary>
    internal async Task UpdateChildrenWith<TChild>(ICRUDRepository<TChild> writer, Enrichment enrichment, T parent, List<TChild> existing)
        where TChild : new()
    {
        var payload = Children(writer, enrichment, parent);
        foreach (var related in payload)
            foreach (var pair in enrichment.Pairs())
                Stamp(related, pair.RelatedKey, Get(parent, pair.SourceProperty));
        var keys = writer.Ids;
        StampDictionaryIdentity(enrichment, payload, existing, keys);
        var keep = payload.Where(row => HasKey(row, keys)).Select(row => KeyOf(row, keys)).ToHashSet();
        foreach (var row in existing.Where(row => !keep.Contains(KeyOf(row, keys))))
            await writer.Delete(row, DeleteEnrichmentStrategy<T>.ChildrenWhere(writer, enrichment, parent));
        foreach (var related in payload)
        {
            if (HasKey(related, keys) && existing.Any(row => KeyOf(row, keys) == KeyOf(related, keys)))
                await writer.Update(related);
            else
                await writer.Create(related);
        }
    }

    public override Task UpdateLinked<TChild>(ICRUDRepository<TChild> writer, Enrichment enrichment, T parent) =>
        UpdateLinkedWith(writer, enrichment, parent, null);

    /// <summary><see cref="UpdateLinked{TChild}"/> for a parent whose current link rows were already loaded (null loads them).</summary>
    internal async Task UpdateLinkedWith<TChild>(ICRUDRepository<TChild> writer, Enrichment enrichment, T parent, List<TChild>? loaded)
        where TChild : new()
    {
        var association = enrichment.Association ?? throw new DatasourceException("Missing association");
        var parentKey = Required(parent, enrichment.SourceProperty, enrichment.DestinationProperty);
        var existing = loaded ?? await DeleteEnrichmentStrategy<T>.LoadLinks(writer, association.Parent, parentKey);
        var wanted = RelatedIds(parent, enrichment);
        var keep = wanted.Select(Text).ToHashSet();
        foreach (var row in existing)
        {
            var id = Value.From(Get(row, association.Related));
            if (id is not Value.Null && keep.Contains(Text(id))) continue;
            await writer.Delete(row, DeleteEnrichmentStrategy<T>.LinkWhere(association, parentKey, id));
        }
        foreach (var id in wanted)
        {
            if (existing.Any(row => Text(Value.From(Get(row, association.Related))) == Text(id)))
                continue;
            var row = new TChild();
            Set(row, association.Parent, parentKey.ToObject());
            Set(row, association.Related, id.ToObject());
            await writer.Create(row);
        }
    }

    static void StampDictionaryIdentity<TChild>(
        Enrichment enrichment,
        IReadOnlyList<TChild> related,
        List<TChild> existing,
        IReadOnlyList<string> ids)
        where TChild : new()
    {
        if (enrichment.Type is not EnrichmentPropertyType.Dictionary) return;
        var keyName = EnrichmentCells.MapKey(enrichment);
        foreach (var child in related)
        {
            if (HasKey(child, ids)) continue;
            var key = Text(Value.From(Get(child, keyName)));
            var stored = existing.FirstOrDefault(row => Text(Value.From(Get(row, keyName))) == key);
            if (stored is null) continue;
            foreach (var name in IdentityNames(ids))
            {
                if (Get(stored, name) is not { } value) continue;
                if (child is System.Collections.IDictionary || child!.GetType().GetProperty(name) is not null)
                    Set(child, name, value);
            }
        }
    }

    static IEnumerable<string> IdentityNames(IReadOnlyList<string> ids) =>
        ids.Concat(["Uuid", "uuid", "Created", "created", "Version", "version"]).Distinct();
}
