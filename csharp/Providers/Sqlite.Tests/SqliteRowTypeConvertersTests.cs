using Datasources;
using Datasources.Sqlite;

namespace Datasources.Sqlite.Tests;

public class SqliteRowTypeConvertersTests
{
    [Fact]
    public void RegistersSqliteRowTypeConverters()
    {
        var types = new SqliteDriver().RowTypeConverters;
        Assert.Contains((typeof(string), typeof(Guid)), types.Keys);
        Assert.Contains((typeof(byte[]), typeof(Guid)), types.Keys);
        Assert.Contains((typeof(Guid), typeof(string)), types.Keys);
        Assert.Contains((typeof(long), typeof(bool)), types.Keys);
        Assert.DoesNotContain((typeof(string), typeof(string)), types.Keys);
        Assert.DoesNotContain((typeof(Guid), typeof(Guid)), types.Keys);
    }

    [Fact]
    public void StringConverterTurnsGuidIntoText()
    {
        var token = Guid.Parse("550e8400-e29b-41d4-a716-446655440000");
        var text = new SqliteDriver().RowTypeConverters[(typeof(Guid), typeof(string))];
        Assert.Equal(new Value.Text(token.ToString("D")), text.Convert(token));
    }

    [Fact]
    public void BoolConverterConvertsLong()
    {
        var boolean = new SqliteDriver().RowTypeConverters[(typeof(long), typeof(bool))];
        Assert.Equal(true, boolean.Convert(1L));
        Assert.Equal(false, boolean.Convert(0L));
    }
}
