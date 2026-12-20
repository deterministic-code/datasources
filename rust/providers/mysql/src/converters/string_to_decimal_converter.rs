use super::fail;
use datasources::{Result, TypeConverter, Value};
use rust_decimal::Decimal;
use std::str::FromStr;

pub struct StringToDecimalConverter;
impl TypeConverter<Value, Value> for StringToDecimalConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Text(text) => Ok(Value::Decimal(
                Decimal::from_str(text)
                    .map_err(|e| datasources::DatasourceError::message(e.to_string()))?
                    .normalize(),
            )),
            other => fail(other, "Decimal"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
