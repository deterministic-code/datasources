use super::{fail, integer_text};
use datasources::{Result, TypeConverter, Value};

pub struct StringToLongConverter;
impl TypeConverter<Value, Value> for StringToLongConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Text(text) => Ok(Value::Int(integer_text(text)?)),
            other => fail(other, "i64"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
