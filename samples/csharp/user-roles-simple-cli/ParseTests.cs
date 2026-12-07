namespace UserRolesSimpleCli.Tests;

public sealed class ParseTests
{
    [Fact]
    public void ParsesCommands()
    {
        AssertParsed("add-user", ["a", "b"], ["add-user", "a", "b"]);
        AssertParsed("add-role", ["admin"], ["add-role", "admin"]);
        AssertParsed("add-group", ["staff"], ["add-group", "staff"]);
        AssertParsed("add-user-role", ["a", "admin"], ["add-user-role", "a", "admin"]);
        AssertParsed("add-user-group", ["a", "staff"], ["add-user-group", "a", "staff"]);
        AssertParsed("enable-user", ["a"], ["enable-user", "a"]);
        AssertParsed("disable-user", ["a"], ["disable-user", "a"]);
        AssertParsed("list-users-roles-groups", [], ["list-users-roles-groups"]);
    }

    static void AssertParsed(string verb, string[] values, string[] args)
    {
        var parsed = Program.Parsed(args);
        Assert.Equal(verb, parsed.Verb);
        Assert.Equal(values, parsed.Values);
    }

    [Theory]
    [InlineData("add-user")]
    [InlineData("add-role")]
    [InlineData("add-group")]
    [InlineData("add-user-role")]
    [InlineData("add-user-group")]
    [InlineData("enable-user")]
    [InlineData("disable-user")]
    [InlineData("nope")]
    public void RejectsBadArgs(string verb) =>
        Assert.Throws<InvalidOperationException>(() => Program.Parsed([verb]));

    [Fact]
    public void RejectsEmpty() =>
        Assert.Contains("list-users-roles-groups", Assert.Throws<InvalidOperationException>(() => Program.Parsed([])).Message);

    [Fact]
    public void RejectsExtraArgs()
    {
        Assert.Throws<InvalidOperationException>(() => Program.Parsed(["add-user", "a", "b", "extra"]));
        Assert.Throws<InvalidOperationException>(() => Program.Parsed(["add-role", "admin", "extra"]));
        Assert.Throws<InvalidOperationException>(() => Program.Parsed(["add-group", "staff", "extra"]));
        Assert.Throws<InvalidOperationException>(() => Program.Parsed(["add-user-role", "a", "admin", "extra"]));
        Assert.Throws<InvalidOperationException>(() => Program.Parsed(["add-user-group", "a", "staff", "extra"]));
        Assert.Throws<InvalidOperationException>(() => Program.Parsed(["enable-user", "a", "extra"]));
        Assert.Throws<InvalidOperationException>(() => Program.Parsed(["disable-user", "a", "extra"]));
        Assert.Throws<InvalidOperationException>(() => Program.Parsed(["list-users-roles-groups", "extra"]));
    }
}
