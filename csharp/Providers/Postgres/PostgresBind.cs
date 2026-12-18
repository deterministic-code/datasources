using System.Text.RegularExpressions;

namespace Datasources.Postgres;

internal static class PostgresBind
{
    const int CacheLimit = 256;
    static readonly object Gate = new();
    static readonly Dictionary<string, (string Sql, string[] Names)> Rewrites = [];
    static readonly Queue<string> RewriteOrder = [];
    static readonly Regex Name = new(@"\$([A-Za-z_][A-Za-z0-9_]*)", RegexOptions.Compiled);

    public static (string Sql, object?[] Values) ToPostgres(string sql, Row parameters)
    {
        var (text, names) = Rewrite(sql);
        return (text, names.Select(name => parameters.TryGetValue(name, out var value) ? PostgresRowTypeConverters.Reverse(value).ToObject() : null).ToArray());
    }

    public static (string Sql, Parameter[] Bound) ToPostgres(string sql, IReadOnlyList<Parameter>? parameters)
    {
        var map = new Dictionary<string, Parameter>(StringComparer.Ordinal);
        if (parameters is not null)
            foreach (var parameter in parameters)
                map[parameter.Name.TrimStart('$', '@', ':')] = parameter;
        var (text, names) = Rewrite(sql);
        return (text, names.Select(name => map.TryGetValue(name, out var parameter)
            ? parameter
            : new Parameter(name, Value.Null.Instance)).ToArray());
    }

    static readonly Regex Token = new(@"\$[A-Za-z_][A-Za-z0-9_]*|'[^']*'|""[^""]*""|`[^`]*`|\b[A-Za-z_][A-Za-z0-9_]*\b", RegexOptions.Compiled);

    static string QuoteMixedCase(string sql) =>
        Token.Replace(sql, match =>
        {
            var token = match.Value;
            return token.StartsWith('$') || token.StartsWith('\'') || token.StartsWith('"') || token.StartsWith('`')
                || !token.Any(char.IsUpper) || !token.Any(char.IsLower)
                ? token
                : $"\"{token}\"";
        });

    static (string Sql, string[] Names) Rewrite(string sql)
    {
        lock (Gate)
        {
            if (Rewrites.TryGetValue(sql, out var hit)) return hit;
        }
        var names = new List<string>();
        var indexOf = new Dictionary<string, int>(StringComparer.Ordinal);
        var text = Name.Replace(QuoteMixedCase(sql), match =>
        {
            var name = match.Groups[1].Value;
            if (!indexOf.TryGetValue(name, out var index))
            {
                index = names.Count;
                indexOf[name] = index;
                names.Add(name);
            }
            return $"${index + 1}";
        });
        var layout = (text, names.ToArray());
        lock (Gate)
        {
            if (Rewrites.TryGetValue(sql, out var hit)) return hit;
            Rewrites[sql] = layout;
            RewriteOrder.Enqueue(sql);
            if (RewriteOrder.Count > CacheLimit) Rewrites.Remove(RewriteOrder.Dequeue());
        }
        return layout;
    }

    public static string IsolationSql(IsolationLevel isolation) => isolation switch
    {
        IsolationLevel.ReadUncommitted => "READ UNCOMMITTED",
        IsolationLevel.ReadCommitted => "READ COMMITTED",
        IsolationLevel.RepeatableRead => "REPEATABLE READ",
        _ => "SERIALIZABLE"
    };
}
