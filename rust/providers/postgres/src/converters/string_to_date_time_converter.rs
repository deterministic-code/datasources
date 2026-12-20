use super::fail;
use chrono::{DateTime, Utc};
use datasources::{Result, TypeConverter, Value};

pub struct StringToDateTimeConverter;
impl TypeConverter<Value, Value> for StringToDateTimeConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Text(text) => Ok(Value::DateTime(
                DateTime::parse_from_rfc3339(text)
                    .map_err(|e| datasources::DatasourceError::message(e.to_string()))?
                    .with_timezone(&Utc),
            )),
            other => fail(other, "DateTime<Utc>"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
