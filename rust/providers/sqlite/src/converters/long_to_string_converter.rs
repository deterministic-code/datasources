use super::fail;
use datasources::{Result, TypeConverter, Value};

pub struct LongToStringConverter;
impl TypeConverter<Value, Value> for LongToStringConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Int(n) => Ok(Value::Text(n.to_string())),
            other => fail(other, "String"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
