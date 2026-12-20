use super::fail;
use datasources::{Result, TypeConverter, Value};

pub struct DecimalToStringConverter;
impl TypeConverter<Value, Value> for DecimalToStringConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Decimal(n) => Ok(Value::Text(n.normalize().to_string())),
            other => fail(other, "String"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
