use super::{fail, integer_of};
use datasources::{Result, TypeConverter, Value};
use rust_decimal::Decimal;

pub struct FloatToLongConverter;
impl TypeConverter<Value, Value> for FloatToLongConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Float(n) => Ok(Value::Int(integer_of(Decimal::from_f64_retain(*n).ok_or_else(
                || datasources::DatasourceError::message("is not a long"),
            )?)?)),
            other => fail(other, "i64"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
