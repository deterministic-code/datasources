use super::fail;
use chrono::{DateTime, Utc};
use datasources::{Result, TypeConverter, Value};

pub fn stamp(date: DateTime<Utc>) -> String {
    date.format("%Y-%m-%d %H:%M:%S%.3f").to_string()
}

pub struct DateTimeToStringConverter;
impl TypeConverter<Value, Value> for DateTimeToStringConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::DateTime(date) => Ok(Value::Text(stamp(*date))),
            other => fail(other, "String"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
