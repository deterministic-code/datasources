using Datasources.Mysql;

namespace Datasources.Mysql.Tests;

public class MysqlRowTypeConvertersTests
{
    [Fact]
    public void RegistersMysqlRowTypeConverters()
    {
        var types = new MysqlDriver().RowTypeConverters;
        Assert.Contains((typeof(string), typeof(Guid)), types.Keys);
        Assert.Contains((typeof(byte[]), typeof(Guid)), types.Keys);
        Assert.Contains((typeof(Guid), typeof(string)), types.Keys);
        Assert.Contains((typeof(long), typeof(bool)), types.Keys);
        Assert.Contains((typeof(string), typeof(byte[])), types.Keys);
        Assert.Contains((typeof(string), typeof(string)), types.Keys);
        Assert.DoesNotContain((typeof(Guid), typeof(Guid)), types.Keys);
    }
}
