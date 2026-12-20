use super::fail;
use chrono::{DateTime, NaiveDateTime, Utc};
use datasources::{Result, TypeConverter, Value};

fn datetime_utc(text: &str) -> Result<DateTime<Utc>> {
    if let Ok(parsed) = DateTime::parse_from_rfc3339(text) {
        return Ok(parsed.with_timezone(&Utc));
    }
    for fmt in [
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
    ] {
        if let Ok(naive) = NaiveDateTime::parse_from_str(text, fmt) {
            return Ok(naive.and_utc());
        }
    }
    Err(datasources::DatasourceError::message(format!(
        "Cannot convert {text} to DateTime<Utc>"
    )))
}

pub struct StringToDateTimeConverter;
impl TypeConverter<Value, Value> for StringToDateTimeConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Text(text) => Ok(Value::DateTime(datetime_utc(text)?)),
            other => fail(other, "DateTime<Utc>"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
