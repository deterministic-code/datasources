use crate::driver::column_sql;
use datasources::{
    AlterAction, AlterTableStatement, AlterTableStatementTextRenderer, Column, ColumnDefault,
    CreateTableStatementTextRenderer, NotNull, TableConstraint,
};

pub struct PostgresAlterTableStatementRenderer;

impl CreateTableStatementTextRenderer for PostgresAlterTableStatementRenderer {
    fn constraint(&self, constraint: &TableConstraint) -> String {
        crate::identifier::render_constraint(self, constraint)
    }

    fn type_name(&self, column: &Column) -> String {
        column_sql(&column.type_name)
            .map(str::to_string)
            .unwrap_or_else(|| column.type_name.clone())
    }

    fn column_default(&self, column: &Column) -> String {
        match column.default.as_ref() {
            Some(value) => {
                let fitted = value.name.as_deref().map(crate::identifier::fit);
                self.write_default(Some(&ColumnDefault::new(
                    value.value.clone(),
                    fitted.as_deref(),
                )))
            }
            None => String::new(),
        }
    }

    fn not_null_sql(&self, value: Option<&NotNull>) -> String {
        match value {
            None => String::new(),
            Some(NotNull { name: None }) => " NOT NULL".into(),
            Some(NotNull { name: Some(name) }) => {
                format!(" CONSTRAINT {} NOT NULL", self.quote(&crate::identifier::fit(name)))
            }
        }
    }
}

impl AlterTableStatementTextRenderer for PostgresAlterTableStatementRenderer {
    fn action_sql(&self, action: &AlterAction) -> String {
        match action {
            AlterAction::AlterColumn(column) => postgres_alter(self, column),
            AlterAction::AddConstraint(constraint) => {
                format!("ADD {}", self.constraint(constraint))
            }
            AlterAction::DropConstraint { name } => {
                format!("DROP CONSTRAINT {}", self.quote(&crate::identifier::fit(name)))
            }
            other => {
                struct DefaultAction;
                impl CreateTableStatementTextRenderer for DefaultAction {}
                impl AlterTableStatementTextRenderer for DefaultAction {}
                DefaultAction.action_sql(other)
            }
        }
    }
}

impl PostgresAlterTableStatementRenderer {
    pub fn render(&self, statement: &AlterTableStatement) -> String {
        self.render_alter(statement)
    }
}

fn postgres_alter(sql: &PostgresAlterTableStatementRenderer, column: &Column) -> String {
    let name = sql.quote(&column.name);
    let default_sql = match &column.default {
        Some(value) => format!("ALTER COLUMN {name} SET DEFAULT {}", value.value),
        None => format!("ALTER COLUMN {name} DROP DEFAULT"),
    };
    let null_sql = match &column.not_null {
        Some(_) => format!("ALTER COLUMN {name} SET NOT NULL"),
        None => format!("ALTER COLUMN {name} DROP NOT NULL"),
    };
    format!(
        "ALTER COLUMN {name} TYPE {}, {default_sql}, {null_sql}",
        sql.type_name(column)
    )
}
