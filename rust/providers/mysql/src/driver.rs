use crate::connection::MysqlConnection;
use crate::converters;
use crate::dml_renderers::mysql_condition_renderer;
use crate::sql_generate;
use crate::statement_renderer::MysqlStatementRenderer;
use crate::transaction::MysqlTransaction;
use datasources::{
    downcast_connection, Column, Command, Connection, DatasourceError, Driver, Information,
    IsolationLevel, Mapping, Result, RoutineParameter, StatementTextRenderer, Transaction,
    TypeConverter, Value,
};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

pub struct MysqlDriver;

impl MysqlDriver {
    pub const QUOTE_LEFT: &'static str = sql_generate::QUOTE_LEFT;
    pub const PROCEDURE_PAYLOAD_TYPE: &'static str = sql_generate::PROCEDURE_PAYLOAD_TYPE;

    pub fn apply_keywords(sql: &str, keyword: &dyn Fn(&str) -> String) -> String {
        sql_generate::apply_keywords(sql, keyword)
    }
    pub const QUOTE_RIGHT: &'static str = sql_generate::QUOTE_RIGHT;

    pub fn statement_text_renderer() -> &'static StatementTextRenderer {
        static DRIVER: MysqlDriver = MysqlDriver;
        Driver::statement_renderer(&DRIVER).expect("mysql")
    }

    pub fn types() -> &'static crate::type_map::TypeMap {
        &*sql_generate::TYPES
    }

    pub fn defaults() -> &'static crate::default_value_converter::DefaultValueConverter {
        &sql_generate::DEFAULTS
    }

    pub fn convert_type(field: &datasources::SpecField) -> Result<String> {
        sql_generate::convert_type(field)
    }

    pub fn convert_default(spec_type: &str, text: &str) -> Result<Option<String>> {
        sql_generate::convert_default(spec_type, text)
    }

    pub fn quote(name: &str) -> String {
        intern(quotes(), name, || {
            if sql_generate::is_keyword(name) || sql_generate::is_verbatim(name) {
                format!("`{name}`")
            } else {
                name.to_string()
            }
        })
    }

    pub fn parameter(name: &str) -> String {
        format!(":{name}")
    }

    pub fn placeholders(sql: &str) -> String {
        intern(placeholders(), sql, || rewrite_placeholders(sql))
    }

    pub fn native_type(column: &Column) -> String {
        column
            .field
            .as_ref()
            .and_then(|field| sql_generate::TYPES.convert_field(field).ok())
            .unwrap_or_else(|| {
                column_sql(&column.type_name)
                    .map(str::to_string)
                    .unwrap_or_else(|| column.type_name.clone())
            })
    }

    pub fn native_default(column: &Column) -> String {
        let Some(default) = &column.default else {
            return String::new();
        };
        let Some(field) = &column.field else {
            return default.value.clone();
        };
        sql_generate::DEFAULTS
            .convert(&field.type_name, &default.value)
            .ok()
            .flatten()
            .unwrap_or_else(|| default.value.clone())
    }

    pub fn utc_now() -> String {
        sql_generate::DEFAULTS
            .convert("datetime", "UtcNow")
            .ok()
            .flatten()
            .unwrap_or_default()
    }

    pub fn native_param(parameter: &RoutineParameter) -> String {
        if parameter.r#type == "payload" {
            return Self::PROCEDURE_PAYLOAD_TYPE.to_string();
        }
        parameter
            .field
            .as_ref()
            .and_then(|field| sql_generate::TYPES.convert_field(field).ok())
            .unwrap_or_else(|| parameter.r#type.clone())
    }
}

static STATEMENTS: LazyLock<StatementTextRenderer> = LazyLock::new(|| {
    StatementTextRenderer::new(
        Some(Box::new(MysqlStatementRenderer)),
        Some(mysql_condition_renderer()),
    )
    .with_keyword_apply(sql_generate::apply_keywords)
});

static INFORMATION: LazyLock<Information> = LazyLock::new(|| {
    Information::new(
        [
            "MySQL / MariaDB server driver.",
            "Full connection, command, transaction, and repository support.",
        ],
        [
            "Overrides SelectInsertedIdStatement to SELECT LAST_INSERT_ID() AS {column}",
            "Overrides CreateTableStatement identity to AUTO_INCREMENT",
            "Overrides CreateTableStatement type mapping (int→INT, uuid→CHAR(36), string/datetime→TEXT, bool→TINYINT, decimal→DECIMAL(18,4), float→DOUBLE, binary→BLOB)",
            "Overrides CreateCreateStoredProcedureStatement to PROCEDURE Create{Plural}",
            "Overrides CreateReadStoredProcedureStatement to PROCEDURE Read{Plural}By{Properties}",
            "Overrides CreateUpdateStoredProcedureStatement to PROCEDURE Update{Plural}By{Properties}",
            "Overrides CreateDeleteStoredProcedureStatement to PROCEDURE Delete{Plural}By{Properties}",
            "Overrides CreateBulkCreateStoredProcedureStatement to PROCEDURE BulkCreate{Plural}",
            "Overrides CreateBulkUpdateStoredProcedureStatement to PROCEDURE BulkUpdate{Plural}",
            "Overrides CreateBulkDeleteStoredProcedureStatement to PROCEDURE BulkDelete{Plural}",
        ],
        [] as [&str; 0],
    )
});

pub(crate) fn column_sql(name: &str) -> Option<&'static str> {
    Some(match name {
        "int" => "INT",
        "uuid" => "CHAR(36)",
        "string" | "datetime" => "TEXT",
        "bool" => "TINYINT",
        "decimal" => "DECIMAL(18,4)",
        "float" => "DOUBLE",
        "binary" => "BLOB",
        _ => return None,
    })
}

impl Driver for MysqlDriver {
    fn connection(&self, options: Option<&HashMap<String, String>>) -> Arc<dyn Connection> {
        MysqlConnection::from_options(options)
    }

    fn command(&self, connection: Arc<dyn Connection>) -> Arc<dyn Command> {
        connection.create_command()
    }

    fn transaction(
        &self,
        connection: Arc<dyn Connection>,
        isolation: IsolationLevel,
    ) -> Arc<dyn Transaction> {
        let conn = downcast_connection::<MysqlConnection>(connection).expect("mysql");
        Arc::new(MysqlTransaction::new(conn.share_pinned(), isolation))
    }

    fn row_type_converters(
        &self,
    ) -> HashMap<String, Box<dyn TypeConverter<Value, Value> + Send + Sync>> {
        converters::row_type_converters()
    }

    fn column_type(&self, name: &str) -> Result<String> {
        column_sql(name)
            .map(str::to_string)
            .ok_or_else(|| DatasourceError::message(format!("Unknown mysql type \"{name}\"")))
    }

    fn type_converter(&self) -> Option<&dyn Mapping<String, String>> {
        Some(&*sql_generate::TYPES)
    }

    fn default_value_converter(&self) -> &dyn datasources::DefaultValueConverter {
        Self::defaults()
    }

    fn statement_renderer(&self) -> Option<&StatementTextRenderer> {
        Some(&STATEMENTS)
    }

    fn information(&self) -> Option<&Information> {
        Some(&INFORMATION)
    }
}

datasources::export_driver!(datasources_mysql_driver, MysqlDriver);

const CACHE_LIMIT: usize = 256;

fn quotes() -> &'static Mutex<HashMap<String, String>> {
    static CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn placeholders() -> &'static Mutex<HashMap<String, String>> {
    static CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn intern(cache: &Mutex<HashMap<String, String>>, key: &str, create: impl FnOnce() -> String) -> String {
    if let Ok(guard) = cache.lock() {
        if let Some(hit) = guard.get(key) {
            return hit.clone();
        }
    }
    let value = create();
    if let Ok(mut guard) = cache.lock() {
        if guard.len() >= CACHE_LIMIT {
            if let Some(old) = guard.keys().next().cloned() {
                guard.remove(&old);
            }
        }
        guard.insert(key.to_string(), value.clone());
    }
    value
}

fn rewrite_placeholders(sql: &str) -> String {
    let chars: Vec<char> = sql.chars().collect();
    let mut out = String::with_capacity(sql.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '$'
            && i + 1 < chars.len()
            && (chars[i + 1].is_ascii_alphabetic() || chars[i + 1] == '_')
        {
            out.push(':');
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                out.push(chars[i]);
                i += 1;
            }
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::MysqlDriver;
    use datasources::Driver;

    #[test]
    fn quote_interns_keywords() {
        assert_eq!(MysqlDriver::quote("order"), "`order`");
        assert_eq!(MysqlDriver::quote("order"), MysqlDriver::quote("order"));
        assert_eq!(MysqlDriver::placeholders("SELECT $id"), "SELECT :id");
        assert_eq!(
            MysqlDriver::placeholders("SELECT $id"),
            MysqlDriver::placeholders("SELECT $id")
        );
    }

    #[test]
    fn maps_column_types() {
        let driver = MysqlDriver;
        assert_eq!(driver.column_type("int").unwrap(), "INT");
        assert_eq!(driver.column_type("uuid").unwrap(), "CHAR(36)");
        assert_eq!(driver.column_type("string").unwrap(), "TEXT");
        assert_eq!(driver.column_type("datetime").unwrap(), "TEXT");
        assert_eq!(driver.column_type("bool").unwrap(), "TINYINT");
        assert_eq!(driver.column_type("decimal").unwrap(), "DECIMAL(18,4)");
        assert_eq!(driver.column_type("float").unwrap(), "DOUBLE");
        assert_eq!(driver.column_type("binary").unwrap(), "BLOB");
        assert_eq!(
            MysqlDriver::defaults()
                .convert("binary", "Hex('ab')")
                .unwrap()
                .as_deref(),
            Some("(X'ab')")
        );
        assert_eq!(
            MysqlDriver::defaults()
                .convert("string", "")
                .unwrap()
                .as_deref(),
            Some("('')")
        );
        assert_eq!(
            MysqlDriver::defaults()
                .convert("string", "hi")
                .unwrap()
                .as_deref(),
            Some("('hi')")
        );
        assert_eq!(
            MysqlDriver::defaults()
                .reverse_convert("binary", "(X'ab')")
                .unwrap(),
            "Hex('ab')"
        );
        assert_eq!(
            MysqlDriver::defaults()
                .reverse_convert("binary", "X'ab'")
                .unwrap(),
            "Hex('ab')"
        );
        assert!(MysqlDriver::defaults()
            .reverse_convert("binary", "X'ab')")
            .is_err());
        assert!(MysqlDriver::defaults()
            .reverse_convert("binary", "(X'ab'")
            .is_err());
        assert_eq!(
            MysqlDriver::defaults()
                .reverse_convert("string", "('hi')")
                .unwrap(),
            "hi"
        );
        assert_eq!(
            MysqlDriver::defaults()
                .reverse_convert("string", "'hi'")
                .unwrap(),
            "hi"
        );
        assert!(MysqlDriver::defaults()
            .reverse_convert("string", "'hi')")
            .is_err());
        assert!(MysqlDriver::defaults()
            .reverse_convert("string", "('hi'")
            .is_err());
        assert!(driver
            .column_type("xml")
            .unwrap_err()
            .to_string()
            .contains("Unknown mysql type \"xml\""));
    }

    #[test]
    fn maps_property_targets() {
        use datasources::converters::RowTypeConverter;
        use datasources::{Row, Value};
        use std::collections::HashMap;

        let driver = MysqlDriver;
        let columns = HashMap::from([
            ("Key".into(), "uuid".into()),
            ("Active".into(), "bool".into()),
            ("Login".into(), "string".into()),
            ("Created".into(), "datetime".into()),
        ]);
        let converter = RowTypeConverter::from(|| driver.row_type_converters(), &columns);
        let row = Row::from([
            (
                "Key".into(),
                Value::from("11111111-1111-1111-1111-111111111111"),
            ),
            ("Active".into(), Value::Int(1)),
            ("Login".into(), Value::from("ada")),
            ("Created".into(), Value::from("2020-01-02T03:04:05.000Z")),
        ]);
        let converted = converter.convert(&row).unwrap();
        assert_eq!(
            converted.get("Key"),
            Some(&Value::from("11111111-1111-1111-1111-111111111111"))
        );
        assert_eq!(converted.get("Active"), Some(&Value::Bool(true)));
        assert_eq!(converted.get("Login"), Some(&Value::from("ada")));
        assert!(matches!(converted.get("Created"), Some(Value::DateTime(_))));
        let stored = converter.reverse_convert(&converted).unwrap();
        assert_eq!(
            stored.get("Key"),
            Some(&Value::from("11111111-1111-1111-1111-111111111111"))
        );
        assert_eq!(stored.get("Active"), Some(&Value::Int(1)));
        assert_eq!(stored.get("Login"), Some(&Value::from("ada")));
        assert_eq!(
            stored.get("Created"),
            Some(&Value::from("2020-01-02 03:04:05.000"))
        );
    }
}
