using Datasources;

namespace Datasources.Tests;

public class SelectFieldAliasesTests
{
    [Fact]
    public void OfCachesEqualAliases()
    {
        string[] fields = ["Contact.Id", "Address.Id"];
        var first = SelectFieldAliases.Of("Contact", fields);
        var second = SelectFieldAliases.Of("Contact", fields);
        Assert.Same(first, second);
        Assert.Equal("Id", first[0]);
        Assert.Equal("AddressId", first[1]);
    }

    [Fact]
    public void SegmentsCachesEqualNames()
    {
        var first = SelectFieldAliases.Segments("Contact.FirstName");
        var second = SelectFieldAliases.Segments("Contact.FirstName");
        Assert.Same(first, second);
        Assert.Equal(["Contact", "FirstName"], first);
    }
}
