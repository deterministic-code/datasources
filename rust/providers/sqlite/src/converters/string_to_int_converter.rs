use super::{fail, integer_text};
use datasources::{Result, TypeConverter, Value};

pub struct StringToIntConverter;
impl TypeConverter<Value, Value> for StringToIntConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Text(text) => Ok(Value::Int(integer_text(text)?)),
            other => fail(other, "i32"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
