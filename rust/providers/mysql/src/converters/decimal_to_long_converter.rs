use super::{fail, integer_of};
use datasources::{Result, TypeConverter, Value};

pub struct DecimalToLongConverter;
impl TypeConverter<Value, Value> for DecimalToLongConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Decimal(n) => Ok(Value::Int(integer_of(*n)?)),
            other => fail(other, "i64"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
