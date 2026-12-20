use super::fail;
use datasources::{Result, TypeConverter, Value};

pub struct LongToBoolConverter;
impl TypeConverter<Value, Value> for LongToBoolConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Int(n) => Ok(Value::Bool(*n != 0)),
            other => fail(other, "bool"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
