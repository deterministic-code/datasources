using Datasources;
using Datasources.Sqlite;

namespace Datasources.Sqlite.Tests;

public class MappingCellConversionsTests
{
    static readonly DateTime Opened = new(2020, 1, 2, 3, 4, 5, DateTimeKind.Utc);
    static readonly Guid Token = Guid.Parse("550e8400-e29b-41d4-a716-446655440000");
    static readonly byte[] Blob = [1, 2, 3, 4];

    static readonly IReadOnlyDictionary<string, string> Columns = new Dictionary<string, string>
    {
        ["Id"] = "integer",
        ["TextToString"] = "string",
        ["TextToInteger"] = "integer",
        ["TextToDecimal"] = "decimal",
        ["TextToDatetime"] = "datetime",
        ["TextToBinary"] = "binary",
        ["TextToGuid"] = "uuid",
        ["IntToInteger"] = "integer",
        ["IntToFloat"] = "float",
        ["IntToDecimal"] = "decimal",
        ["IntToBoolean"] = "boolean",
        ["FloatToInteger"] = "integer",
        ["FloatToFloat"] = "float",
        ["FloatToDecimal"] = "decimal",
        ["DecimalToInteger"] = "integer",
        ["DecimalToFloat"] = "float",
        ["DecimalToDecimal"] = "decimal",
        ["BoolToBoolean"] = "boolean",
        ["DatetimeToDatetime"] = "datetime",
        ["BinaryToBinary"] = "binary",
        ["BinaryToGuid"] = "uuid",
        ["GuidToString"] = "string",
        ["GuidToGuid"] = "uuid",
    };

    static RowTypeConverter Converter() =>
        RowTypeConverter.From(new SqliteDriver().RowTypeConverters, Columns);

    [Fact]
    public void ConvertsMappingCellDriverCells()
    {
        var row = Converter().Convert(new Row
        {
            ["Id"] = 1L,
            ["TextToString"] = "ada",
            ["TextToInteger"] = "10",
            ["TextToDecimal"] = "10.50",
            ["TextToDatetime"] = "2020-01-02T03:04:05.000Z",
            ["TextToBinary"] = System.Text.Encoding.Latin1.GetString(Blob),
            ["TextToGuid"] = Token.ToString("D"),
            ["IntToInteger"] = 10L,
            ["IntToFloat"] = 10L,
            ["IntToDecimal"] = 7L,
            ["IntToBoolean"] = 1L,
            ["FloatToInteger"] = 10.0,
            ["FloatToFloat"] = 10.9,
            ["FloatToDecimal"] = 10.5,
            ["DecimalToDecimal"] = "10.50000000000000",
            ["BoolToBoolean"] = 1L,
            ["DatetimeToDatetime"] = Opened,
            ["BinaryToBinary"] = Blob,
            ["BinaryToGuid"] = Token.ToByteArray(),
            ["GuidToString"] = Token.ToString("D"),
            ["GuidToGuid"] = Token,
        });
        Conversion.Equal(10L, row["TextToInteger"]);
        Conversion.Equal(10.50m, row["TextToDecimal"]);
        Assert.Equal(new Value.DateTime(Opened), row["TextToDatetime"]);
        Assert.Equal(Blob, row["TextToBinary"].ToObject());
        Assert.Equal(
            Blob,
            Converter().Convert(new Row { ["TextToBinary"] = Convert.ToBase64String(Blob) })["TextToBinary"].ToObject());
        Conversion.Equal(10L, row["FloatToInteger"]);
        Conversion.Equal(10.50m, row["DecimalToDecimal"]);
        Assert.Equal(new Value.Bool(true), row["IntToBoolean"]);
        Assert.Equal(new Value.DateTime(Opened), row["DatetimeToDatetime"]);
        Assert.Equal(new Value.Guid(Token), row["BinaryToGuid"]);
        Assert.Equal(
            new Value.Guid(Token),
            Converter().Convert(new Row { ["BinaryToGuid"] = System.Text.Encoding.UTF8.GetBytes(Token.ToString("D")) })["BinaryToGuid"]);
        Assert.Equal(new Value.Guid(Token), row["GuidToGuid"]);
    }

    [Fact]
    public void EqualIgnoresTrailingZerosButNotADifferentValue()
    {
        Conversion.Equal(10L, "10.0");
        Conversion.Equal(10.0m, "10.0000");
        Conversion.Equal(10L, 10.0);
        Assert.ThrowsAny<Exception>(() => Conversion.Equal(10L, "10.0001"));
    }

    [Fact]
    public void RejectsDottedIntegerTextOnMappingCell()
    {
        var converter = Converter();
        Conversion.Equal(10L, converter.Convert(new Row { ["TextToInteger"] = "10.0" })["TextToInteger"]);
        Conversion.Equal(10L, converter.Convert(new Row { ["FloatToInteger"] = "10.0" })["FloatToInteger"]);
        Conversion.Equal(
            10L,
            converter.Convert(new Row { ["DecimalToInteger"] = "10.00000000000000" })["DecimalToInteger"]);
        Assert.Throws<FormatException>(() => converter.Convert(new Row { ["DecimalToInteger"] = "10.50000000000000" }));
    }

    [Fact]
    public void ReverseConvertKeepsIntegerAndIsoDatetime()
    {
        var stored = Converter().ReverseConvert(new Row
        {
            ["IntToInteger"] = 10L,
            ["DatetimeToDatetime"] = Opened,
            ["DecimalToDecimal"] = 10.50m,
        });
        Conversion.Equal(10L, stored["IntToInteger"]);
        Assert.Equal(new Value.Text("2020-01-02T03:04:05.000Z"), stored["DatetimeToDatetime"]);
        Conversion.Equal(10.50m, stored["DecimalToDecimal"]);
    }

    [Fact]
    public void ConvertsAndReversesTheMappingCellMatrix()
    {
        var converter = Converter();
        var row = converter.Convert(new Row
        {
            ["Id"] = 1L,
            ["TextToString"] = "ada",
            ["TextToInteger"] = "10.0",
            ["TextToDecimal"] = "10.50",
            ["TextToDatetime"] = "2020-01-02T03:04:05.000Z",
            ["TextToBinary"] = System.Text.Encoding.Latin1.GetString(Blob),
            ["TextToGuid"] = Token.ToString("D"),
            ["IntToInteger"] = 10L,
            ["IntToFloat"] = 10L,
            ["IntToDecimal"] = 7L,
            ["IntToBoolean"] = 1L,
            ["FloatToInteger"] = 10.0,
            ["FloatToFloat"] = 10.9,
            ["FloatToDecimal"] = 10.5,
            ["DecimalToInteger"] = 10.00000000000000m,
            ["DecimalToFloat"] = "1.23456789012346",
            ["DecimalToDecimal"] = "10.50000000000000",
            ["BoolToBoolean"] = 0L,
            ["DatetimeToDatetime"] = Opened,
            ["BinaryToBinary"] = Blob,
            ["BinaryToGuid"] = Token.ToByteArray(),
            ["GuidToString"] = Token.ToString("D"),
            ["GuidToGuid"] = Token,
        });
        Conversion.Equal(1L, row["Id"]);
        Assert.Equal(new Value.Text("ada"), row["TextToString"]);
        Conversion.Equal(10L, row["TextToInteger"]);
        Conversion.Equal(10.50m, row["TextToDecimal"]);
        Assert.Equal(new Value.DateTime(Opened), row["TextToDatetime"]);
        Assert.Equal(Blob, row["TextToBinary"].ToObject());
        Assert.Equal(new Value.Guid(Token), row["TextToGuid"]);
        Conversion.Equal(10L, row["IntToInteger"]);
        Conversion.Equal(10d, row["IntToFloat"]);
        Conversion.Equal(7m, row["IntToDecimal"]);
        Assert.Equal(new Value.Bool(true), row["IntToBoolean"]);
        Conversion.Equal(10L, row["FloatToInteger"]);
        Conversion.Equal(10.9, row["FloatToFloat"]);
        Conversion.Equal(10.5m, row["FloatToDecimal"]);
        Conversion.Equal(10L, row["DecimalToInteger"]);
        Conversion.Equal(1.23456789012346, row["DecimalToFloat"]);
        Conversion.Equal(10.50m, row["DecimalToDecimal"]);
        Assert.Equal(new Value.Bool(false), row["BoolToBoolean"]);
        Assert.Equal(new Value.DateTime(Opened), row["DatetimeToDatetime"]);
        Assert.Equal(Blob, row["BinaryToBinary"].ToObject());
        Assert.Equal(new Value.Guid(Token), row["BinaryToGuid"]);
        Assert.Equal(new Value.Text(Token.ToString("D")), row["GuidToString"]);
        Assert.Equal(new Value.Guid(Token), row["GuidToGuid"]);
        var stored = converter.ReverseConvert(new Row
        {
            ["IntToInteger"] = 10L,
            ["IntToBoolean"] = true,
            ["BoolToBoolean"] = false,
            ["FloatToInteger"] = 10L,
            ["DecimalToInteger"] = 10L,
            ["DecimalToFloat"] = 1.23456789012346,
            ["DecimalToDecimal"] = 10.50m,
            ["DatetimeToDatetime"] = Opened,
            ["BinaryToGuid"] = Token,
        });
        Conversion.Equal(10L, stored["IntToInteger"]);
        Conversion.Equal(1L, stored["IntToBoolean"]);
        Conversion.Equal(0L, stored["BoolToBoolean"]);
        Conversion.Equal(10L, stored["FloatToInteger"]);
        Conversion.Equal(10L, stored["DecimalToInteger"]);
        Conversion.Equal(1.23456789012346, stored["DecimalToFloat"]);
        Conversion.Equal(10.50m, stored["DecimalToDecimal"]);
        Assert.Equal(new Value.Text("2020-01-02T03:04:05.000Z"), stored["DatetimeToDatetime"]);
        Assert.Equal(new Value.Text(Token.ToString("D")), stored["BinaryToGuid"]);
    }
}
