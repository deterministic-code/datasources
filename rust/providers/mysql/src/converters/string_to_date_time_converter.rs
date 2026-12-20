use super::fail;
use chrono::{DateTime, NaiveDateTime, Utc};
use datasources::{Result, TypeConverter, Value};

pub struct StringToDateTimeConverter;
impl TypeConverter<Value, Value> for StringToDateTimeConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Text(text) => Ok(Value::DateTime(
                DateTime::parse_from_rfc3339(text)
                    .map(|parsed| parsed.with_timezone(&Utc))
                    .or_else(|_| {
                        NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S%.f")
                            .or_else(|_| NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S"))
                            .map(|naive| naive.and_utc())
                    })
                    .map_err(|e| datasources::DatasourceError::message(e.to_string()))?,
            )),
            other => fail(other, "DateTime<Utc>"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
