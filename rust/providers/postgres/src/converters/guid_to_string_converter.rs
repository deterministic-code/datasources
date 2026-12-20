use super::fail;
use datasources::{Result, TypeConverter, Value};

pub struct GuidToStringConverter;
impl TypeConverter<Value, Value> for GuidToStringConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Uuid(id) => Ok(Value::Text(id.to_string())),
            other => fail(other, "String"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
