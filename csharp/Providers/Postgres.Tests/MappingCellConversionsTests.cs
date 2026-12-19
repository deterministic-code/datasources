using Datasources;
using Datasources.Postgres;

namespace Datasources.Postgres.Tests;

public class MappingCellConversionsTests
{
    static readonly DateTime Opened = new(2020, 1, 2, 3, 4, 5, DateTimeKind.Utc);
    static readonly Guid Token = Guid.Parse("550e8400-e29b-41d4-a716-446655440000");
    static readonly byte[] Blob = [1, 2, 3, 4];

    static readonly IReadOnlyDictionary<string, string> Columns = new Dictionary<string, string>
    {
        ["TextToInteger"] = "integer",
        ["TextToDecimal"] = "decimal",
        ["TextToDatetime"] = "datetime",
        ["TextToBinary"] = "binary",
        ["TextToGuid"] = "uuid",
        ["FloatToInteger"] = "integer",
        ["DecimalToInteger"] = "integer",
        ["DecimalToDecimal"] = "decimal",
        ["DatetimeToDatetime"] = "datetime",
        ["IntToBoolean"] = "boolean",
        ["BinaryToGuid"] = "uuid",
        ["GuidToGuid"] = "uuid",
        ["GuidToString"] = "string",
        ["IntToDecimal"] = "decimal",
        ["FloatToDecimal"] = "decimal",
        ["DecimalToFloat"] = "float",
        ["IntToInteger"] = "integer",
        ["IntToFloat"] = "float",
        ["FloatToFloat"] = "float",
        ["BoolToBoolean"] = "boolean",
        ["BinaryToBinary"] = "binary",
        ["TextToString"] = "string",
    };

    static RowTypeConverter Converter() =>
        RowTypeConverter.From(new PostgresDriver().RowTypeConverters, Columns);

    [Fact]
    public void ConvertsMappingCellDriverCells()
    {
        var row = Converter().Convert(new Row
        {
            ["TextToInteger"] = "10",
            ["TextToDecimal"] = "10.50",
            ["TextToDatetime"] = "2020-01-02T03:04:05.000Z",
            ["TextToBinary"] = System.Text.Encoding.Latin1.GetString(Blob),
            ["FloatToInteger"] = 10.0,
            ["DecimalToDecimal"] = "10.50000000000000",
            ["DatetimeToDatetime"] = Opened,
            ["IntToBoolean"] = 1L,
        });
        Conversion.Equal(10L, row["TextToInteger"]);
        Conversion.Equal(10.50m, row["TextToDecimal"]);
        Assert.Equal(new Value.DateTime(Opened), row["TextToDatetime"]);
        Assert.Equal(new byte[] { 1, 2, 3, 4 }, row["TextToBinary"].ToObject());
        Assert.Equal(
            new byte[] { 1, 2, 3, 4 },
            Converter().Convert(new Row { ["TextToBinary"] = "\\x01020304" })["TextToBinary"].ToObject());
        Conversion.Equal(10L, row["FloatToInteger"]);
        Conversion.Equal(10.50m, row["DecimalToDecimal"]);
        Assert.Equal(new Value.DateTime(Opened), row["DatetimeToDatetime"]);
        Assert.Equal(new Value.Bool(true), row["IntToBoolean"]);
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
    public void ReverseConvertWritesIsoDatetime()
    {
        var stored = Converter().ReverseConvert(new Row
        {
            ["DatetimeToDatetime"] = Opened,
            ["DecimalToDecimal"] = 10.50m,
        });
        Assert.Equal(new Value.Text("2020-01-02T03:04:05.000Z"), stored["DatetimeToDatetime"]);
        Conversion.Equal(10.50m, stored["DecimalToDecimal"]);
    }

    [Fact]
    public void ConvertsAndReversesTheMappingCellMatrix()
    {
        var converter = Converter();
        var row = converter.Convert(new Row
        {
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
            ["DecimalToInteger"] = 10.00000000000000m,
            ["DecimalToFloat"] = "1.23456789012346",
            ["DecimalToDecimal"] = "10.50000000000000",
            ["BoolToBoolean"] = true,
            ["DatetimeToDatetime"] = Opened,
            ["BinaryToBinary"] = Blob,
            ["BinaryToGuid"] = Token.ToByteArray(),
            ["GuidToString"] = Token.ToString("D"),
            ["GuidToGuid"] = Token,
        });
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
        Assert.Equal(new Value.Bool(true), row["BoolToBoolean"]);
        Assert.Equal(new Value.DateTime(Opened), row["DatetimeToDatetime"]);
        Assert.Equal(Blob, row["BinaryToBinary"].ToObject());
        Assert.Equal(new Value.Guid(Token), row["BinaryToGuid"]);
        Assert.Equal(
            new Value.Guid(Token),
            converter.Convert(new Row { ["BinaryToGuid"] = System.Text.Encoding.UTF8.GetBytes(Token.ToString("D")) })["BinaryToGuid"]);
        Assert.Equal(new Value.Text(Token.ToString("D")), row["GuidToString"]);
        Assert.Equal(new Value.Guid(Token), row["GuidToGuid"]);
        Conversion.Equal(10L, converter.Convert(new Row { ["DecimalToInteger"] = 10.00000000000000m })["DecimalToInteger"]);
        Assert.Throws<FormatException>(() => converter.Convert(new Row { ["DecimalToInteger"] = 10.5m }));
        var stored = converter.ReverseConvert(new Row
        {
            ["IntToBoolean"] = true,
            ["BoolToBoolean"] = false,
            ["DecimalToInteger"] = 10L,
            ["DecimalToFloat"] = 1.23456789012346,
            ["DecimalToDecimal"] = 10.50m,
            ["DatetimeToDatetime"] = Opened,
            ["BinaryToGuid"] = Token,
        });
        Conversion.Equal(1L, stored["IntToBoolean"]);
        Conversion.Equal(0L, stored["BoolToBoolean"]);
        Conversion.Equal(10L, stored["DecimalToInteger"]);
        Conversion.Equal(1.23456789012346, stored["DecimalToFloat"]);
        Conversion.Equal(10.50m, stored["DecimalToDecimal"]);
        Assert.Equal(new Value.Text("2020-01-02T03:04:05.000Z"), stored["DatetimeToDatetime"]);
        Assert.Equal(new Value.Text(Token.ToString("D")), stored["BinaryToGuid"]);
    }
}
