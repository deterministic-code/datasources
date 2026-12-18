using System.Globalization;

namespace Datasources;

public sealed class FlatToNestedMapper : IFlatToNestedMapper
{
    readonly record struct GroupPlan(string Key, IReadOnlyDictionary<string, string> Fields, string DestKey);
    readonly record struct DictPlan(string Key, string Value);

    readonly Dictionary<string, string> scalars = [];
    readonly Dictionary<string, GroupPlan> groups = [];
    readonly Dictionary<string, DictPlan> dictionaries = [];
    readonly string parentDest;

    public TypeMap Spec { get; }

    public FlatToNestedMapper(TypeMap spec)
    {
        Spec = spec;
        foreach (var (name, field) in spec.Fields)
            (field switch
            {
                TypeMapField.Column(var source) => (Action)(() => scalars[name] = source),
                TypeMapField.Group(var map) => () => groups[name] = Plan(map),
                TypeMapField.Dictionary(var key, var value) => () => dictionaries[name] = new(key, value),
                _ => () => throw new InvalidOperationException($"{spec.Key}: empty field")
            })();
        parentDest = DestOf(scalars, spec.Key);
    }

    public IReadOnlyList<Dictionary<string, MappedValue>> Map(IEnumerable<Row> rows) =>
        Collapse(rows.Select(row => Nested ? MapRow(row) : Passthrough(row)));

    public IReadOnlyList<Dictionary<string, MappedValue>> Map(
        IEnumerable<Dictionary<string, MappedValue>> rows) =>
        Collapse(rows);

    public IReadOnlyList<Row> ReverseMap(IReadOnlyList<Dictionary<string, MappedValue>> values) =>
        [.. values.SelectMany(Explode)];

    IEnumerable<Row> IMapper<IEnumerable<Row>, IReadOnlyList<Dictionary<string, MappedValue>>>.ReverseMap(
        IReadOnlyList<Dictionary<string, MappedValue>> values) =>
        ReverseMap(values);

    bool Nested => groups.Count > 0 || dictionaries.Count > 0;

    Dictionary<string, MappedValue> MapRow(Row value)
    {
        var dest = new Dictionary<string, MappedValue>(scalars.Count + groups.Count + dictionaries.Count);
        foreach (var (name, column) in scalars)
            dest[name] = new MappedValue.Cell(Cell(value, column));
        foreach (var (name, group) in groups)
            dest[name] = new MappedValue.Many(
                CellKey(Cell(value, group.Key)) is null
                    ? []
                    : [Child(value, group)]);
        foreach (var (name, dict) in dictionaries)
            dest[name] = new MappedValue.Map(
                CellKey(Cell(value, dict.Key)) is not { } key
                    ? []
                    : new Dictionary<string, Value> { [key] = Cell(value, dict.Value) });
        return dest;
    }

    Dictionary<string, MappedValue> Child(Row value, GroupPlan group)
    {
        var child = new Dictionary<string, MappedValue>(group.Fields.Count);
        foreach (var (field, column) in group.Fields)
            child[field] = new MappedValue.Cell(Cell(value, column));
        return child;
    }

    IReadOnlyList<Dictionary<string, MappedValue>> Collapse(
        IEnumerable<Dictionary<string, MappedValue>> rows)
    {
        var capacity = rows is IReadOnlyCollection<Dictionary<string, MappedValue>> listed ? listed.Count : 0;
        var byParent = new Dictionary<string, Dictionary<string, MappedValue>>(capacity);
        var seen = new HashSet<string>(capacity);
        foreach (var item in rows)
        {
            var parent = MappedKey(item, parentDest);
            if (parent is null) continue;
            if (byParent.TryAdd(parent, item))
            {
                Mark(seen, parent, item);
                continue;
            }
            Merge(byParent[parent], item, parent, seen);
        }
        return [.. byParent.Values];
    }

    IEnumerable<Row> Explode(Dictionary<string, MappedValue> value)
    {
        IEnumerable<Row> rows = [Scalars(value)];
        foreach (var (name, group) in groups)
        {
            var children = value.GetValueOrDefault(name) is MappedValue.Many { Items.Count: > 0 } many
                ? many.Items
                : [new Dictionary<string, MappedValue>()];
            rows = rows.SelectMany(row => children.Select(child => With(row, group, child)));
        }
        foreach (var (name, dict) in dictionaries)
        {
            var entries = value.GetValueOrDefault(name) is MappedValue.Map { Items.Count: > 0 } map
                ? map.Items.Select(pair => ((string?)pair.Key, pair.Value))
                : [(null, Value.Null.Instance)];
            rows = rows.SelectMany(row => entries.Select(entry => With(row, dict, entry.Item1, entry.Item2)));
        }
        return rows;
    }

    Row Scalars(Dictionary<string, MappedValue> value)
    {
        var row = new Row();
        foreach (var (name, column) in scalars)
            row[column] = value.TryGetValue(name, out var mapped) && mapped is MappedValue.Cell(var cell)
                ? cell
                : Value.Null.Instance;
        return row;
    }

    static Row With(Row row, GroupPlan group, Dictionary<string, MappedValue> child)
    {
        var next = new Row(row);
        foreach (var (field, column) in group.Fields)
            next[column] = child is not null
                && child.TryGetValue(field, out var item)
                && item is MappedValue.Cell(var cell)
                ? cell
                : Value.Null.Instance;
        return next;
    }

    static Row With(Row row, DictPlan dict, string? key, Value value)
    {
        var next = new Row(row)
        {
            [dict.Key] = key is null ? Value.Null.Instance : new Value.Text(key),
            [dict.Value] = value
        };
        return next;
    }

    void Mark(HashSet<string> seen, string parent, Dictionary<string, MappedValue> item)
    {
        foreach (var (name, group) in groups)
        {
            if (item.GetValueOrDefault(name) is not MappedValue.Many(var children)) continue;
            foreach (var child in children)
            {
                var key = MappedKey(child, group.DestKey);
                if (key is not null) seen.Add($"{parent}:{name}:{key}");
            }
        }
        foreach (var (name, _) in dictionaries)
        {
            if (item.GetValueOrDefault(name) is not MappedValue.Map(var entries)) continue;
            foreach (var key in entries.Keys)
                seen.Add($"{parent}:{name}:{key}");
        }
    }

    void Merge(
        Dictionary<string, MappedValue> into,
        Dictionary<string, MappedValue> from,
        string parent,
        HashSet<string> seen)
    {
        foreach (var (name, group) in groups)
        {
            if (into.GetValueOrDefault(name) is not MappedValue.Many(var dest)
                || from.GetValueOrDefault(name) is not MappedValue.Many(var source))
                continue;
            foreach (var child in source)
            {
                var key = MappedKey(child, group.DestKey);
                if (key is null || !seen.Add($"{parent}:{name}:{key}")) continue;
                dest.Add(child);
            }
        }
        foreach (var (name, _) in dictionaries)
        {
            if (into.GetValueOrDefault(name) is not MappedValue.Map(var dest)
                || from.GetValueOrDefault(name) is not MappedValue.Map(var source))
                continue;
            foreach (var (key, cell) in source)
                if (seen.Add($"{parent}:{name}:{key}"))
                    dest[key] = cell;
        }
    }

    static GroupPlan Plan(TypeMapGroup map)
    {
        var fields = map.Fields
            .Where(pair => pair.Value is TypeMapField.Column)
            .ToDictionary(pair => pair.Key, pair => ((TypeMapField.Column)pair.Value).Source);
        return new(map.Key, fields, DestOf(fields, map.Key));
    }

    static string DestOf(IReadOnlyDictionary<string, string> fields, string column) =>
        fields.FirstOrDefault(pair => pair.Value == column).Key ?? column;

    static Value Cell(Row row, string column) =>
        row.TryGetValue(column, out var value) ? value : Value.Null.Instance;

    static Dictionary<string, MappedValue> Passthrough(Row row) =>
        row.ToDictionary(pair => pair.Key, pair => (MappedValue)new MappedValue.Cell(pair.Value));

    static string? MappedKey(Dictionary<string, MappedValue> row, string name) =>
        row.TryGetValue(name, out var mapped) && mapped is MappedValue.Cell(var value)
            ? CellKey(value)
            : null;

    static string? CellKey(Value value) => value switch
    {
        Value.Null => null,
        Value.Int(var number) => number.ToString(CultureInfo.InvariantCulture),
        Value.Text(var text) => text,
        Value.Bool(var flag) => flag.ToString(),
        Value.Float(var number) => number.ToString(CultureInfo.InvariantCulture),
        _ => value.ToObject()?.ToString()
    };
}
