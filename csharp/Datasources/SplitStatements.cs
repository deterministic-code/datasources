namespace Datasources;

public static class SplitStatements
{
    const string DefaultSeparator = "GO";

    public static IReadOnlyList<string> Split(string sql) => Split(sql, DefaultSeparator);

    public static IReadOnlyList<string> Split(string sql, string separator)
    {
        var parts = new List<string>();
        var lines = new List<string>();
        foreach (var line in sql.Replace("\r\n", "\n").Replace('\r', '\n').Split('\n'))
        {
            if (line.Trim().Equals(separator, StringComparison.OrdinalIgnoreCase))
            {
                Add(parts, lines);
                lines.Clear();
                continue;
            }
            lines.Add(line);
        }
        Add(parts, lines);
        return parts;
    }

    const int CacheLimit = 256;
    static readonly object Gate = new();
    static readonly Dictionary<string, string[]> Cached = [];
    static readonly Queue<string> CachedOrder = [];

    public static IReadOnlyList<string> Parameters(string sql)
    {
        lock (Gate)
        {
            if (Cached.TryGetValue(sql, out var hit)) return hit;
        }
        var names = new List<string>();
        var seen = new HashSet<string>();
        for (var i = 0; i < sql.Length; i++)
        {
            var prefix = sql[i];
            if (prefix is not ('$' or ':' or '@')) continue;
            var end = i + 1;
            while (end < sql.Length && Id(sql[end])) end++;
            if (end == i + 1) continue;
            if (prefix == '$' && end < sql.Length && sql[end] == '$')
            {
                i = end;
                continue;
            }
            var name = sql[(i + 1)..end];
            if (seen.Add(name)) names.Add(name);
            i = end - 1;
        }
        var stored = names.ToArray();
        lock (Gate)
        {
            if (Cached.TryGetValue(sql, out var hit)) return hit;
            Cached[sql] = stored;
            CachedOrder.Enqueue(sql);
            if (CachedOrder.Count > CacheLimit) Cached.Remove(CachedOrder.Dequeue());
        }
        return stored;
    }

    static void Add(List<string> parts, List<string> lines)
    {
        var part = string.Join('\n', lines).Trim();
        if (part.Length > 0) parts.Add(part);
    }

    static bool Id(char c) => char.IsLetterOrDigit(c) || c == '_';
}
