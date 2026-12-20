use super::fail;
use datasources::{Result, TypeConverter, Value};

pub struct StringToFloatConverter;
impl TypeConverter<Value, Value> for StringToFloatConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Text(text) => {
                let n: f64 = text
                    .parse()
                    .map_err(|e: std::num::ParseFloatError| datasources::DatasourceError::message(e.to_string()))?;
                if !n.is_finite() {
                    return fail(from, "f64");
                }
                Ok(Value::Float(n))
            }
            other => fail(other, "f64"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
