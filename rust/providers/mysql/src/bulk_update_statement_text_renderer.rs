use crate::MysqlDriver;
use datasources::{BulkUpdateStatement, BulkUpdateStatementTextRenderer, Value};

pub struct MysqlBulkUpdateStatementTextRenderer;

impl MysqlBulkUpdateStatementTextRenderer {
    pub fn render(statement: &BulkUpdateStatement) -> String {
        let table = MysqlDriver::quote(statement.table());
        let assigns = statement
            .set()
            .iter()
            .map(|column| {
                format!(
                    "{table}.{} = data.{}",
                    MysqlDriver::quote(column),
                    MysqlDriver::quote(column)
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        let on = statement
            .ids()
            .iter()
            .map(|column| {
                format!(
                    "{table}.{} = data.{}",
                    MysqlDriver::quote(column),
                    MysqlDriver::quote(column)
                )
            })
            .collect::<Vec<_>>()
            .join(" AND ");
        format!(
            "UPDATE {table} JOIN {} ON {on} SET {assigns}",
            BulkUpdateStatementTextRenderer::source_sql(statement, cell)
        )
    }
}

fn cell(column: &str, index: usize, _value: &Value) -> String {
    format!("${column}__{index} AS {}", MysqlDriver::quote(column))
}
