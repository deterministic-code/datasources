using Datasources.Mysql;

namespace Datasources.Mysql.Tests;

public class MysqlRowTypeConvertersTests
{
    [Fact]
    public void RegistersMysqlRowTypeConverters()
    {
        var types = new MysqlDriver().RowTypeConverters;
        Assert.Equal(
            [
                "boolean", "datetime", "uuid", "decimal", "float", "binary", "integer",
                "unsignedinteger", "smallinteger", "unsignedsmallinteger", "biginteger", "unsignedbiginteger",
                "string",
            ],
            types.Keys);
    }
}
