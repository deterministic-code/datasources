use super::fail;
use datasources::{Result, TypeConverter, Value};

pub struct LongToFloatConverter;
impl TypeConverter<Value, Value> for LongToFloatConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Int(n) => Ok(Value::Float(*n as f64)),
            other => fail(other, "f64"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
