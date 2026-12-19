using Datasources;
using Datasources.Sqlite;

namespace Datasources.Sqlite.Tests;

public class SqliteRowTypeConvertersTests
{
    [Fact]
    public void RegistersSqliteRowTypeConverters()
    {
        var types = new SqliteDriver().RowTypeConverters;
        Assert.Equal(
            [
                "boolean", "datetime", "uuid", "decimal", "float", "binary", "integer",
                "unsignedinteger", "smallinteger", "unsignedsmallinteger", "biginteger", "unsignedbiginteger",
                "string",
            ],
            types.Keys);
    }

    [Fact]
    public void ConvertsBigintTextFloorThroughUnsignedInteger()
    {
        var schema = new Schema(new Dictionary<string, SchemaColumn>
        {
            ["Floor"] = new("unsignedinteger", true, false),
        });
        var integer = new SqliteDriver().RowTypeConverters["integer"];
        var missed = RowTypeConverter.From(
            new Dictionary<string, TypeConverter<Value, Value>> { ["integer"] = integer },
            schema.Types);
        Assert.Equal("2", missed.Convert(new Row { ["Floor"] = "2" })["Floor"]);
        var converted = RowTypeConverter.From(new SqliteDriver().RowTypeConverters, schema.Types);
        Assert.Equal(2L, converted.Convert(new Row { ["Floor"] = "2" })["Floor"]);
    }

    [Fact]
    public void StringConverterTurnsGuidIntoText()
    {
        var token = Guid.Parse("550e8400-e29b-41d4-a716-446655440000");
        var text = new SqliteDriver().RowTypeConverters["string"];
        Assert.Equal(new Value.Text(token.ToString("D")), text.Convert(token));
        Assert.Equal(new Value.Text("ada"), text.Convert("ada"));
    }

    [Fact]
    public void IntegerConverterParsesTextAndLeavesStringUnchanged()
    {
        var integer = new SqliteDriver().RowTypeConverters["integer"];
        Assert.Equal(7L, integer.Convert("007"));
        Assert.Equal(5L, integer.Convert("+5"));
    }

    [Fact]
    public void BoolConverterConvertsLong()
    {
        var boolean = new SqliteDriver().RowTypeConverters["boolean"];
        Assert.Equal(true, boolean.Convert(1L));
        Assert.Equal(false, boolean.Convert(0L));
    }
}
