use super::fail;
use datasources::{Result, TypeConverter, Value};

pub struct DateTimeToStringConverter;
impl TypeConverter<Value, Value> for DateTimeToStringConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::DateTime(date) => Ok(Value::Text(Value::iso_datetime(*date))),
            other => fail(other, "String"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
