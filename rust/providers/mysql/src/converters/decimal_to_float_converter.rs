use super::fail;
use datasources::{Result, TypeConverter, Value};
use rust_decimal::prelude::ToPrimitive;

pub struct DecimalToFloatConverter;
impl TypeConverter<Value, Value> for DecimalToFloatConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Decimal(n) => n
                .to_f64()
                .map(Value::Float)
                .ok_or_else(|| datasources::DatasourceError::message("Cannot convert Decimal to f64")),
            other => fail(other, "f64"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
