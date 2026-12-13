namespace Datasources.Tests;

public class SplitStatementsTests
{
    [Fact]
    public void SplitsOnAWholeLineSeparator()
    {
        Assert.Equal(["SELECT 1"], SplitStatements.Split("SELECT 1"));
        Assert.Equal(["SELECT 1 AS id; SELECT 2 AS id"], SplitStatements.Split("SELECT 1 AS id; SELECT 2 AS id"));
        var mysql = "CREATE PROCEDURE add_user()\nBEGIN\n  INSERT INTO t VALUES (1);\nEND";
        Assert.Equal([mysql], SplitStatements.Split(mysql));
        Assert.Equal(
            ["DROP PROCEDURE IF EXISTS bulk_create_user;", "CREATE PROCEDURE bulk_create_user()\nBEGIN\n  INSERT INTO t VALUES (1);\nEND;"],
            SplitStatements.Split("DROP PROCEDURE IF EXISTS bulk_create_user;\nGO\nCREATE PROCEDURE bulk_create_user()\nBEGIN\n  INSERT INTO t VALUES (1);\nEND;"));
        Assert.Equal(["SELECT 'GO' AS id; SELECT 2"], SplitStatements.Split("SELECT 'GO' AS id; SELECT 2"));
        Assert.Equal(["SELECT 1", "SELECT 2"], SplitStatements.Split("SELECT 1\nGO\nSELECT 2"));
        Assert.Equal(["SELECT 1"], SplitStatements.Split("GO\nSELECT 1"));
        Assert.Equal(["SELECT 1;", "SELECT 2"], SplitStatements.Split("SELECT 1;\ngo\nSELECT 2"));
        Assert.Equal(["SELECT 1;"], SplitStatements.Split("SELECT 1;\nGO \t"));
        Assert.Equal(["SELECT 1;\nG"], SplitStatements.Split("SELECT 1;\nG"));
        Assert.Equal(["SELECT 1;\nGOING"], SplitStatements.Split("SELECT 1;\nGOING"));
        Assert.Equal(["SELECT 1;\nGO SELECT 2"], SplitStatements.Split("SELECT 1;\nGO SELECT 2"));
        Assert.Equal(["SELECT 1", "SELECT 2"], SplitStatements.Split("SELECT 1\nBATCH\nSELECT 2", "BATCH"));
    }

    [Fact]
    public void ParameterTokenUsesAWordBoundary()
    {
        Assert.True(SplitStatements.UsesParameter("INSERT INTO t (is_enabled) VALUES ($is_enabled__10)", "is_enabled__10"));
        Assert.False(SplitStatements.UsesParameter("INSERT INTO t (is_enabled) VALUES ($is_enabled__10)", "is_enabled__1"));
        Assert.True(SplitStatements.UsesParameter("$is_enabled__1", "is_enabled__1"));
        Assert.Equal(
            ["a__0", "b__0", "a__1", "b__1"],
            SplitStatements.Parameters("INSERT INTO t (a, b) VALUES ($a__0, $b__0), ($a__1, $b__1)"));
    }
}
