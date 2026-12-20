use super::fail;
use datasources::{Result, TypeConverter, Value};
use rust_decimal::Decimal;

pub struct LongToDecimalConverter;
impl TypeConverter<Value, Value> for LongToDecimalConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Int(n) => Ok(Value::Decimal(Decimal::from(*n))),
            other => fail(other, "Decimal"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
