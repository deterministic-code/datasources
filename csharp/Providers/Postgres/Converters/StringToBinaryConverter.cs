using System.Text;
using Datasources;

namespace Datasources.Postgres;

internal sealed class StringToBinaryConverter : TypeConverter<Value, Value>
{
    internal static bool IsBase64(string text)
    {
        text = text.Trim();
        if (text.Length < 4 || text.Length % 4 != 0 || !text.Contains('=', StringComparison.Ordinal))
            return false;
        foreach (var c in text)
            if (!char.IsAsciiLetterOrDigit(c) && c is not '+' and not '/' and not '=')
                return false;
        try
        {
            System.Convert.FromBase64String(text);
            return true;
        }
        catch (FormatException)
        {
            return false;
        }
    }

    static byte[]? Hex(string text)
    {
        text = text.Trim();
        if (text.Length < 4 || (text.Length & 1) != 0
            || !text.StartsWith("\\x", StringComparison.OrdinalIgnoreCase))
            return null;
        try
        {
            return System.Convert.FromHexString(text[2..]);
        }
        catch (FormatException)
        {
            return null;
        }
    }

    public override Value Convert(Value from)
    {
        if (from is not Value.Text(var text))
            throw new DatasourceException($"Cannot convert {from.GetType().Name} to byte[]");
        if (IsBase64(text))
            return new Value.Binary(System.Convert.FromBase64String(text.Trim()));
        if (Hex(text) is byte[] hex)
            return new Value.Binary(hex);
        return new Value.Binary(Encoding.Latin1.GetBytes(text));
    }

    public override Value ReverseConvert(Value to) => to;
}
