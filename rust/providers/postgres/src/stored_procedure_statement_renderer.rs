use datasources::{
    CreateBulkCreateStoredProcedureStatement, CreateBulkDeleteStoredProcedureStatement,
    CreateBulkUpdateStoredProcedureStatement, CreateCreateStoredProcedureStatement,
    CreateDeleteStoredProcedureStatement, CreateNestedReadStoredProcedureStatement,
    CreateReadStoredProcedureStatement, CreateUpdateStoredProcedureStatement,
    DefaultStatementTextRenderer, RoutineParameter,
};

pub struct PostgresStoredProcedureStatementRenderer;

fn params(list: &[RoutineParameter]) -> String {
    list.iter()
        .map(|p| format!("  {} {}", p.name, crate::PostgresDriver::native_param(p)))
        .collect::<Vec<_>>()
        .join(",\n")
}

fn type_of(parameters: &[RoutineParameter], name: &str) -> String {
    parameters
        .iter()
        .find(|p| p.name == name)
        .map(|p| p.r#type.clone())
        .unwrap_or_else(|| panic!("missing parameter \"{name}\""))
}

fn binary(parameter: &RoutineParameter) -> bool {
    parameter.r#type.eq_ignore_ascii_case("binary")
}

fn json_type(parameter: &RoutineParameter) -> String {
    if binary(parameter) {
        return "text".to_string();
    }
    crate::driver::column_sql(&parameter.r#type)
        .map(str::to_string)
        .unwrap_or_else(|| parameter.r#type.clone())
}

fn quote(name: &str) -> String {
    crate::PostgresDriver::quote(name)
}

fn match_of(columns: &[String], key: &str) -> Vec<String> {
    if columns.is_empty() {
        vec![key.to_string()]
    } else {
        columns.to_vec()
    }
}

fn recordset(columns: &[RoutineParameter]) -> String {
    columns
        .iter()
        .map(|c| format!("{} {}", quote(&c.name), json_type(c)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn insert_columns(columns: &[RoutineParameter]) -> String {
    columns
        .iter()
        .map(|c| quote(&c.name))
        .collect::<Vec<_>>()
        .join(", ")
}

fn select_list(columns: &[RoutineParameter]) -> String {
    columns
        .iter()
        .map(|c| {
            if binary(c) {
                format!("decode({}, 'base64')", quote(&c.name))
            } else {
                quote(&c.name)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn assign(column: &RoutineParameter) -> String {
    if binary(column) {
        format!(
            "{} = decode(x.{}, 'base64')",
            quote(&column.name),
            quote(&column.name)
        )
    } else {
        format!("{} = x.{}", quote(&column.name), quote(&column.name))
    }
}

impl PostgresStoredProcedureStatementRenderer {
    pub fn render_create(&self, statement: &CreateCreateStoredProcedureStatement) -> String {
        format!(
            "CREATE OR REPLACE FUNCTION {}(\n{}\n) RETURNS {} LANGUAGE plpgsql AS $$\nDECLARE\n  new_id {};\nBEGIN\n  INSERT INTO {} ({})\n  VALUES ({})\n  RETURNING {} INTO new_id;\n  RETURN new_id;\nEND;\n$$",
            statement.name(),
            params(statement.parameters()),
            statement.key_type(),
            statement.key_type(),
            crate::PostgresDriver::quote(statement.table()),
            statement.parameters().iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", "),
            statement.parameters().iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", "),
            statement.key(),
        )
    }

    pub fn render_nested_read(&self, statement: &CreateNestedReadStoredProcedureStatement) -> String {
        let select = DefaultStatementTextRenderer::instance().render(&statement.select());
        let signature = statement
            .arguments()
            .iter()
            .map(|argument| format!("{} {}", argument.parameter.name, argument.parameter.r#type))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "CREATE OR REPLACE FUNCTION {}({}) RETURNS SETOF RECORD\nLANGUAGE sql AS $$ {}; $$",
            statement.name(),
            signature,
            select
        )
    }

    pub fn render_read(&self, statement: &CreateReadStoredProcedureStatement) -> String {
        let aliased = statement.columns().iter().map(|c| format!("t.{c}")).collect::<Vec<_>>().join(", ");
        if statement.by_properties().is_empty() {
            return format!(
                "CREATE OR REPLACE FUNCTION {}() RETURNS SETOF {}\nLANGUAGE sql AS $$ SELECT {aliased} FROM {} t ORDER BY t.{}; $$",
                statement.name(),
                crate::PostgresDriver::quote(statement.table()),
                crate::PostgresDriver::quote(statement.table()),
                statement.key(),
            );
        }
        let signature = statement
            .by_properties()
            .iter()
            .map(|c| format!("{c} {}", type_of(statement.parameters(), c)))
            .collect::<Vec<_>>()
            .join(", ");
        let pred = statement
            .by_properties()
            .iter()
            .map(|c| format!("t.{c} = {}.{c}", statement.name()))
            .collect::<Vec<_>>()
            .join(" AND ");
        format!(
            "CREATE OR REPLACE FUNCTION {}({signature}) RETURNS SETOF {}\nLANGUAGE sql AS $$ SELECT {aliased} FROM {} t WHERE {pred}; $$",
            statement.name(),
            crate::PostgresDriver::quote(statement.table()),
            crate::PostgresDriver::quote(statement.table()),
        )
    }

    pub fn render_update(&self, statement: &CreateUpdateStoredProcedureStatement) -> String {
        let mut sets: Vec<_> = statement
            .writable()
            .iter()
            .map(|c| format!("    {c} = {}.{c}", statement.name()))
            .collect();
        if let Some(audit) = statement.audit_updated() {
            if let Some(param) = statement.parameters().iter().find(|p| p.name.contains("new_updated")) {
                sets.push(format!("    {audit} = {}.{}", statement.name(), param.name));
            }
        }
        let by = if statement.by_properties().is_empty() {
            vec![statement.key().to_string()]
        } else {
            statement.by_properties().to_vec()
        };
        let pred = by
            .iter()
            .map(|c| format!("t.{c} = {}.{c}", statement.name()))
            .collect::<Vec<_>>()
            .join(" AND ");
        format!(
            "CREATE OR REPLACE FUNCTION {}(\n{}\n) RETURNS INT LANGUAGE plpgsql AS $$\nDECLARE\n  affected INT;\nBEGIN\n  UPDATE {} t\n  SET\n{}\n  WHERE {pred};\n  GET DIAGNOSTICS affected = ROW_COUNT;\n  RETURN affected;\nEND;\n$$",
            statement.name(),
            params(statement.parameters()),
            crate::PostgresDriver::quote(statement.table()),
            sets.join(",\n"),
        )
    }

    pub fn render_delete(&self, statement: &CreateDeleteStoredProcedureStatement) -> String {
        let by = if statement.by_properties().is_empty() {
            vec![statement.key().to_string()]
        } else {
            statement.by_properties().to_vec()
        };
        let signature = by
            .iter()
            .map(|c| format!("{c} {}", type_of(statement.parameters(), c)))
            .collect::<Vec<_>>()
            .join(", ");
        let pred = by
            .iter()
            .map(|c| format!("t.{c} = {}.{c}", statement.name()))
            .collect::<Vec<_>>()
            .join(" AND ");
        format!(
            "CREATE OR REPLACE FUNCTION {}({signature}) RETURNS INT LANGUAGE plpgsql AS $$\nDECLARE\n  affected INT;\nBEGIN\n  DELETE FROM {} t WHERE {pred};\n  GET DIAGNOSTICS affected = ROW_COUNT;\n  RETURN affected;\nEND;\n$$",
            statement.name(),
            crate::PostgresDriver::quote(statement.table()),
        )
    }

    pub fn render_bulk_create(&self, statement: &CreateBulkCreateStoredProcedureStatement) -> String {
        let insert = format!(
            "  INSERT INTO {} ({})\n    SELECT {}\n    FROM jsonb_to_recordset({}) AS x({})",
            crate::PostgresDriver::quote(statement.table()),
            insert_columns(statement.columns()),
            select_list(statement.columns()),
            statement.payload().name,
            recordset(statement.columns()),
        );
        if !statement.returns_ids() {
            return format!(
                "CREATE OR REPLACE PROCEDURE {}({} jsonb)\nLANGUAGE plpgsql AS $$\nBEGIN\n{insert};\nEND;\n$$",
                statement.name(),
                statement.payload().name,
            );
        }
        let key = quote(statement.key());
        format!(
            "CREATE OR REPLACE PROCEDURE {}({} jsonb, INOUT ids jsonb DEFAULT NULL)\nLANGUAGE plpgsql AS $$\nBEGIN\n  WITH inserted AS (\n{insert}\n    RETURNING {key}\n  )\n  SELECT COALESCE(jsonb_agg({key}), '[]'::jsonb) INTO ids FROM inserted;\nEND;\n$$",
            statement.name(),
            statement.payload().name,
        )
    }

    pub fn render_bulk_update(&self, statement: &CreateBulkUpdateStoredProcedureStatement) -> String {
        let matched = match_of(statement.match_columns(), statement.key());
        let sets = statement
            .columns()
            .iter()
            .filter(|c| !matched.iter().any(|name| name == &c.name))
            .map(assign)
            .collect::<Vec<_>>()
            .join(", ");
        let where_sql = matched
            .iter()
            .map(|name| format!("t.{} = x.{}", quote(name), quote(name)))
            .collect::<Vec<_>>()
            .join(" AND ");
        format!(
            "CREATE OR REPLACE PROCEDURE {}({} jsonb)\nLANGUAGE plpgsql AS $$\nBEGIN\n  UPDATE {} t SET\n    {sets}\n  FROM jsonb_to_recordset({}) AS x({})\n  WHERE {where_sql};\nEND;\n$$",
            statement.name(),
            statement.payload().name,
            crate::PostgresDriver::quote(statement.table()),
            statement.payload().name,
            recordset(statement.columns()),
        )
    }

    pub fn render_bulk_delete(&self, statement: &CreateBulkDeleteStoredProcedureStatement) -> String {
        let matched = match_of(statement.match_columns(), statement.key());
        let columns = matched
            .iter()
            .map(|name| {
                statement
                    .columns()
                    .iter()
                    .find(|c| c.name == *name)
                    .cloned()
                    .unwrap_or_else(|| panic!("{}: missing key column \"{name}\"", statement.name()))
            })
            .collect::<Vec<_>>();
        let where_sql = matched
            .iter()
            .map(|name| format!("t.{} = x.{}", quote(name), quote(name)))
            .collect::<Vec<_>>()
            .join(" AND ");
        format!(
            "CREATE OR REPLACE PROCEDURE {}({} jsonb)\nLANGUAGE plpgsql AS $$\nBEGIN\n  DELETE FROM {} t\n  USING jsonb_to_recordset({}) AS x({})\n  WHERE {where_sql};\nEND;\n$$",
            statement.name(),
            statement.payload().name,
            crate::PostgresDriver::quote(statement.table()),
            statement.payload().name,
            recordset(&columns),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use datasources::{
        NestedSelectBuilder, NestedSelectBuilderOptions, NestedSelectType, NestedWhereArgument,
    };

    #[test]
    fn renders_nested_read() {
        let nested = NestedSelectBuilder::build(
            &NestedSelectType::new(
                "Contact",
                "Id",
                vec!["Id".into(), "Email".into()],
                vec![],
            ),
            NestedSelectBuilderOptions::default(),
        );
        let sql = PostgresStoredProcedureStatementRenderer.render_nested_read(
            &CreateNestedReadStoredProcedureStatement::new(
                "ReadContactsByEmail",
                nested,
                vec![NestedWhereArgument::new(
                    "Contact.Email",
                    RoutineParameter {
                        name: "email".into(),
                        r#type: "varchar".into(),
                        field: None,
                    },
                )],
            ),
        );
        assert!(sql.contains("RETURNS SETOF RECORD"));
    }
}
