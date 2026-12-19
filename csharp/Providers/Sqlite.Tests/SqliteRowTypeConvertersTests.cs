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
                "boolean", "datetime", "uuid", "decimal", "float", "binary",
                "string",
            ],
            types.Keys);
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
    public void BoolConverterConvertsLong()
    {
        var boolean = new SqliteDriver().RowTypeConverters["boolean"];
        Assert.Equal(true, boolean.Convert(1L));
        Assert.Equal(false, boolean.Convert(0L));
    }
}
