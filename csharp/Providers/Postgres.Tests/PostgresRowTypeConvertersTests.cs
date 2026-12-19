using Datasources.Postgres;

namespace Datasources.Postgres.Tests;

public class PostgresRowTypeConvertersTests
{
    [Fact]
    public void Base64()
    {
        Assert.True(StringToBinaryConverter.IsBase64("AA=="));
        Assert.False(StringToBinaryConverter.IsBase64("ada"));
        Assert.False(StringToBinaryConverter.IsBase64("===="));
    }

    [Fact]
    public void RegistersPostgresRowTypeConverters()
    {
        var types = new PostgresDriver().RowTypeConverters;
        Assert.Contains((typeof(string), typeof(Guid)), types.Keys);
        Assert.Contains((typeof(byte[]), typeof(Guid)), types.Keys);
        Assert.Contains((typeof(Guid), typeof(string)), types.Keys);
        Assert.Contains((typeof(long), typeof(bool)), types.Keys);
        Assert.Contains((typeof(string), typeof(byte[])), types.Keys);
        Assert.DoesNotContain((typeof(string), typeof(string)), types.Keys);
        Assert.DoesNotContain((typeof(Guid), typeof(Guid)), types.Keys);
    }
}
