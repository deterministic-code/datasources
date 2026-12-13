using Datasources;

namespace Datasources.Mysql;

internal sealed class MysqlStatementRenderer(StatementTextRenderer text) : StatementRenderer(text)
{
    public override string Visit(SelectStatement select) =>
        new MysqlSelectStatementTextRenderer(Text).Render(select);

    public override string Visit(InsertStatement insert) =>
        new MysqlInsertStatementTextRenderer().Render(insert);

    public override string Visit(UpdateStatement update) =>
        new MysqlUpdateStatementTextRenderer(Text).Render(update);

    public override string Visit(DeleteStatement delete) =>
        new MysqlDeleteStatementTextRenderer(Text).Render(delete);

    public override string Visit(BulkInsertStatement insert)
    {
        var sql = new MysqlBulkInsertStatementTextRenderer().Render(insert);
        if (string.IsNullOrEmpty(insert.Returning) || insert.Rows.Count == 0)
            return sql;
        var column = insert.Returning;
        var selects = Enumerable.Range(0, insert.Rows.Count).Select(index =>
            index == 0
                ? $"SELECT LAST_INSERT_ID() AS {column}"
                : $"SELECT LAST_INSERT_ID() + {index} AS {column}");
        return $"{sql}\nGO\n{string.Join(" UNION ALL ", selects)}";
    }

    public override string Visit(BulkDeleteStatement delete) =>
        new MysqlBulkDeleteStatementTextRenderer().Render(delete);

    public override string Visit(SelectInsertedIdStatement inserted) =>
        new MysqlSelectInsertedIdStatementTextRenderer().Render(inserted);

    public override string Visit(CreateTableStatement create) =>
        new MysqlCreateTableStatementRenderer().Render(create);

    public override string Visit(AlterTableStatement alter) =>
        new MysqlAlterTableStatementRenderer().Render(alter);

    public override string Visit(DropIndexStatement index) =>
        new MysqlDropIndexStatementRenderer().Render(index);

    public override string Visit(BulkUpdateStatement update) =>
        new MysqlBulkUpdateStatementTextRenderer().Render(update);

    public override string Visit(CreateTriggerStatement trigger) =>
        new MysqlCreateTriggerStatementRenderer().Render(trigger);

    public override string Visit(DropTriggerStatement trigger) =>
        $"DROP TRIGGER IF EXISTS {MysqlDriver.Quote(MysqlIdentifier.Fit(trigger.Name))}";

    public override string Visit(DropRoutineStatement routine) =>
        new MysqlDropRoutineStatementRenderer().Render(routine);

    public override string Visit(CreateCreateStoredProcedureStatement statement) =>
        new MysqlStoredProcedureStatementRenderer().Render(statement);

    public override string Visit(CreateReadStoredProcedureStatement statement) =>
        new MysqlStoredProcedureStatementRenderer().Render(statement);

    public override string Visit(CreateNestedReadStoredProcedureStatement statement) =>
        new MysqlStoredProcedureStatementRenderer().Render(statement);

    public override string Visit(CreateUpdateStoredProcedureStatement statement) =>
        new MysqlStoredProcedureStatementRenderer().Render(statement);

    public override string Visit(CreateDeleteStoredProcedureStatement statement) =>
        new MysqlStoredProcedureStatementRenderer().Render(statement);

    public override string Visit(CreateBulkCreateStoredProcedureStatement statement) =>
        new MysqlStoredProcedureStatementRenderer().Render(statement);

    public override string Visit(CreateBulkUpdateStoredProcedureStatement statement) =>
        new MysqlStoredProcedureStatementRenderer().Render(statement);

    public override string Visit(CreateBulkDeleteStoredProcedureStatement statement) =>
        new MysqlStoredProcedureStatementRenderer().Render(statement);

    public override string Visit(SqlSeedStatement seed) =>
        new MysqlSqlSeedStatementRenderer().Render(seed);

    public override string Visit(DropTableStatement drop) =>
        new MysqlDropTableStatementRenderer().Render(drop);

    public override string Visit(CreateIndexStatement index) =>
        new MysqlCreateIndexStatementRenderer().Render(index);

    public override string Visit(ForeignKeyStatement key) =>
        new MysqlForeignKeyStatementRenderer().Render(key);

    public override string Visit(RebuildTableStatement rebuild) =>
        new MysqlRebuildTableStatementRenderer().Render(rebuild);

    public override IReadOnlyList<IStatement> Procedures(ProcedureSource source) =>
        SqlProcedureStatements.Of(source);
}
