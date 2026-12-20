use super::date_time_to_string_converter::stamp;
use super::fail;
use chrono::{DateTime, Utc};
use datasources::{Result, TypeConverter, Value};

pub struct IsoTextToMysqlStampConverter;
impl TypeConverter<Value, Value> for IsoTextToMysqlStampConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Text(text) if text.contains('T') => Ok(DateTime::parse_from_rfc3339(text)
                .map(|parsed| Value::Text(stamp(parsed.with_timezone(&Utc))))
                .unwrap_or_else(|_| from.clone())),
            Value::Text(_) => Ok(from.clone()),
            other => fail(other, "String"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
