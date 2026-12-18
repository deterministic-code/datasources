use datasources::{
    CreateBulkCreateStoredProcedureStatement, CreateBulkDeleteStoredProcedureStatement,
    CreateBulkUpdateStoredProcedureStatement, CreateCreateStoredProcedureStatement,
    CreateDeleteStoredProcedureStatement, CreateNestedReadStoredProcedureStatement,
    CreateReadStoredProcedureStatement, CreateUpdateStoredProcedureStatement,
    DefaultStatementTextRenderer, RoutineParameter,
};

pub struct MysqlStoredProcedureStatementRenderer;

fn params(list: &[RoutineParameter]) -> String {
    list.iter()
        .map(|p| format!("  IN {} {}", p.name, crate::MysqlDriver::native_param(p)))
        .collect::<Vec<_>>()
        .join(",\n")
}

fn where_cols(columns: &[String]) -> String {
    columns
        .iter()
        .map(|c| format!("t.{c} = {c}"))
        .collect::<Vec<_>>()
        .join(" AND ")
}

fn binary(parameter: &RoutineParameter) -> bool {
    parameter.r#type.eq_ignore_ascii_case("binary")
}

fn json_type(parameter: &RoutineParameter) -> String {
    if binary(parameter) {
        return "TEXT".to_string();
    }
    crate::driver::column_sql(&parameter.r#type)
        .map(str::to_string)
        .unwrap_or_else(|| parameter.r#type.clone())
}

fn quote(name: &str) -> String {
    crate::MysqlDriver::quote(name)
}

fn qualified(alias: &str, name: &str) -> String {
    format!("{alias}.{}", quote(name))
}

fn match_of(columns: &[String], key: &str) -> Vec<String> {
    if columns.is_empty() {
        vec![key.to_string()]
    } else {
        columns.to_vec()
    }
}

fn json_columns(columns: &[RoutineParameter]) -> String {
    columns
        .iter()
        .map(|c| format!("{} {} PATH '$.{}'", quote(&c.name), json_type(c), c.name))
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
                format!("FROM_BASE64({})", quote(&c.name))
            } else {
                quote(&c.name)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn text(parameter: &RoutineParameter) -> bool {
    parameter.r#type.eq_ignore_ascii_case("string")
}

fn equal(column: Option<&RoutineParameter>, name: &str) -> String {
    let left = qualified("c", name);
    let right = qualified("payload_rows", name);
    if column.is_some_and(text) {
        format!("{left} COLLATE utf8mb4_0900_ai_ci = {right} COLLATE utf8mb4_0900_ai_ci")
    } else {
        format!("{left} = {right}")
    }
}

fn assign(column: &RoutineParameter, alias: &str) -> String {
    if binary(column) {
        format!(
            "{} = FROM_BASE64({})",
            qualified("c", &column.name),
            qualified(alias, &column.name)
        )
    } else {
        format!(
            "{} = {}",
            qualified("c", &column.name),
            qualified(alias, &column.name)
        )
    }
}

fn procedure(name: &str, signature: &str, body: &str) -> String {
    format!(
        "DROP PROCEDURE IF EXISTS {name};\nGO\nCREATE PROCEDURE {name}({signature})\nBEGIN\n{body}\nEND;"
    )
}

fn by_or_key(by: &[String], key: &str) -> Vec<String> {
    if by.is_empty() {
        vec![key.to_string()]
    } else {
        by.to_vec()
    }
}

fn type_of(parameters: &[RoutineParameter], name: &str) -> String {
    parameters
        .iter()
        .find(|p| p.name == name)
        .map(|p| p.r#type.clone())
        .unwrap_or_else(|| panic!("missing parameter \"{name}\""))
}

impl MysqlStoredProcedureStatementRenderer {
    pub fn render_create(&self, statement: &CreateCreateStoredProcedureStatement) -> String {
        let generated = statement.generated_key();
        let insert_cols = if generated {
            statement.columns().join(", ")
        } else {
            statement
                .parameters()
                .iter()
                .map(|p| p.name.clone())
                .collect::<Vec<_>>()
                .join(", ")
        };
        let vals = if generated {
            statement
                .columns()
                .iter()
                .map(|c| if c == statement.key() { "new_id".into() } else { c.clone() })
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            statement
                .parameters()
                .iter()
                .map(|p| p.name.clone())
                .collect::<Vec<_>>()
                .join(", ")
        };
        let body = if generated {
            format!(
                "  DECLARE new_id VARCHAR(36);\n  SET new_id = UUID();\n  INSERT INTO {} ({insert_cols})\n  VALUES ({vals});\n  SELECT new_id AS {};",
                statement.table(),
                statement.key()
            )
        } else {
            format!(
                "  INSERT INTO {} ({insert_cols})\n  VALUES ({vals});\n  SELECT LAST_INSERT_ID() AS {};",
                statement.table(),
                statement.key()
            )
        };
        procedure(
            statement.name(),
            &format!("\n{}\n", params(statement.parameters())),
            &body,
        )
    }

    pub fn render_nested_read(&self, statement: &CreateNestedReadStoredProcedureStatement) -> String {
        let select = DefaultStatementTextRenderer::instance().render(&statement.select());
        let signature = statement
            .arguments()
            .iter()
            .map(|argument| format!("IN {} {}", argument.parameter.name, argument.parameter.r#type))
            .collect::<Vec<_>>()
            .join(", ");
        procedure(statement.name(), &signature, &format!("  {select};"))
    }

    pub fn render_read(&self, statement: &CreateReadStoredProcedureStatement) -> String {
        let aliased = statement
            .columns()
            .iter()
            .map(|c| format!("t.{c}"))
            .collect::<Vec<_>>()
            .join(", ");
        if statement.by_properties().is_empty() {
            return procedure(
                statement.name(),
                "",
                &format!(
                    "  SELECT {aliased} FROM {} t ORDER BY t.{};",
                    statement.table(),
                    statement.key()
                ),
            );
        }
        let signature = statement
            .by_properties()
            .iter()
            .map(|c| format!("IN {c} {}", type_of(statement.parameters(), c)))
            .collect::<Vec<_>>()
            .join(", ");
        procedure(
            statement.name(),
            &signature,
            &format!(
                "  SELECT {aliased} FROM {} t WHERE {};",
                statement.table(),
                where_cols(statement.by_properties())
            ),
        )
    }

    pub fn render_update(&self, statement: &CreateUpdateStoredProcedureStatement) -> String {
        let mut sets: Vec<_> = statement
            .writable()
            .iter()
            .map(|c| format!("    t.{c}     = {c}"))
            .collect();
        if let Some(audit) = statement.audit_updated() {
            if let Some(param) = statement.parameters().iter().find(|p| p.name.contains("new_updated")) {
                sets.push(format!("    t.{audit} = {}", param.name));
            }
        }
        let by = by_or_key(statement.by_properties(), statement.key());
        procedure(
            statement.name(),
            &format!("\n{}\n", params(statement.parameters())),
            &format!(
                "  UPDATE {} t\n  SET\n{}\n  WHERE {};\n  SELECT ROW_COUNT() AS affected;",
                statement.table(),
                sets.join(",\n"),
                where_cols(&by)
            ),
        )
    }

    pub fn render_delete(&self, statement: &CreateDeleteStoredProcedureStatement) -> String {
        let by = by_or_key(statement.by_properties(), statement.key());
        let signature = by
            .iter()
            .map(|c| format!("IN {c} {}", type_of(statement.parameters(), c)))
            .collect::<Vec<_>>()
            .join(", ");
        procedure(
            statement.name(),
            &signature,
            &format!(
                "  DELETE t FROM {} t WHERE {};\n  SELECT ROW_COUNT() AS affected;",
                statement.table(),
                where_cols(&by)
            ),
        )
    }

    pub fn render_bulk_create(&self, statement: &CreateBulkCreateStoredProcedureStatement) -> String {
        let payload = format!(
            "IN {} {}",
            statement.payload().name,
            crate::MysqlDriver::native_param(statement.payload())
        );
        let signature = if statement.returns_ids() {
            format!("{payload}, OUT ids JSON")
        } else {
            payload
        };
        let insert = format!(
            "  INSERT INTO {} ({})\n  SELECT {}\n  FROM JSON_TABLE({}, '$[*]' COLUMNS (\n    {}\n  )) AS payload_rows;",
            crate::MysqlDriver::quote(statement.table()),
            insert_columns(statement.columns()),
            select_list(statement.columns()),
            statement.payload().name,
            json_columns(statement.columns()),
        );
        let body = if statement.returns_ids() {
            format!("{insert}\n  GET DIAGNOSTICS @n = ROW_COUNT;\n  SET @first = LAST_INSERT_ID();\n  SET ids = IFNULL((\n    SELECT JSON_ARRAYAGG(@first + n.ord - 1)\n    FROM JSON_TABLE(\n      CONCAT('[', REPEAT('null,', GREATEST(@n, 1) - 1), 'null]'),\n      '$[*]' COLUMNS (ord FOR ORDINALITY)\n    ) AS n\n    WHERE @n > 0 AND n.ord <= @n\n  ), JSON_ARRAY());")
        } else {
            insert
        };
        procedure(statement.name(), &signature, &body)
    }

    pub fn render_bulk_update(&self, statement: &CreateBulkUpdateStoredProcedureStatement) -> String {
        let matched = match_of(statement.match_columns(), statement.key());
        let sets = statement
            .columns()
            .iter()
            .filter(|c| !matched.iter().any(|name| name == &c.name))
            .map(|c| assign(c, "payload_rows"))
            .collect::<Vec<_>>()
            .join(", ");
        let on = matched
            .iter()
            .map(|name| {
                equal(
                    statement.columns().iter().find(|column| column.name == *name),
                    name,
                )
            })
            .collect::<Vec<_>>()
            .join(" AND ");
        procedure(
            statement.name(),
            &format!(
                "IN {} {}",
                statement.payload().name,
                crate::MysqlDriver::native_param(statement.payload())
            ),
            &format!(
                "  UPDATE {} c\n  JOIN JSON_TABLE({}, '$[*]' COLUMNS (\n    {}\n  )) AS payload_rows ON {on}\n  SET {sets};",
                crate::MysqlDriver::quote(statement.table()),
                statement.payload().name,
                json_columns(statement.columns()),
            ),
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
        let on = columns
            .iter()
            .map(|column| equal(Some(column), &column.name))
            .collect::<Vec<_>>()
            .join(" AND ");
        procedure(
            statement.name(),
            &format!(
                "IN {} {}",
                statement.payload().name,
                crate::MysqlDriver::native_param(statement.payload())
            ),
            &format!(
                "  DELETE c FROM {} c JOIN JSON_TABLE({}, '$[*]' COLUMNS ({})) AS payload_rows ON {on};",
                crate::MysqlDriver::quote(statement.table()),
                statement.payload().name,
                json_columns(&columns),
            ),
        )
    }
}
