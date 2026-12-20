use super::fail;
use datasources::{Result, TypeConverter, Value};

pub struct BoolToLongConverter;
impl TypeConverter<Value, Value> for BoolToLongConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Bool(flag) => Ok(Value::Int(if *flag { 1 } else { 0 })),
            other => fail(other, "i64"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
