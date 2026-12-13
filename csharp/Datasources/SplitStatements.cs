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

    public static IReadOnlyList<string> Parameters(string sql)
    {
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
        return names;
    }

    public static bool UsesParameter(string sql, string name) =>
        Parameters(sql).Contains(name.TrimStart('$', '@', ':'));

    static void Add(List<string> parts, List<string> lines)
    {
        var part = string.Join('\n', lines).Trim();
        if (part.Length > 0) parts.Add(part);
    }

    static bool Id(char c) => char.IsLetterOrDigit(c) || c == '_';
}
