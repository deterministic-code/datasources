use super::fail;
use datasources::{Result, TypeConverter, Value};
use rust_decimal::Decimal;

pub struct FloatToDecimalConverter;
impl TypeConverter<Value, Value> for FloatToDecimalConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Float(n) if n.is_finite() => Ok(Value::Decimal(
                Decimal::from_f64_retain(*n)
                    .ok_or_else(|| {
                        datasources::DatasourceError::message("Cannot convert f64 to Decimal")
                    })?
                    .normalize(),
            )),
            other => fail(other, "Decimal"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
