use super::fail;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use datasources::{Result, TypeConverter, Value};

pub struct StringToBinaryConverter;
impl TypeConverter<Value, Value> for StringToBinaryConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Text(text) => Ok(Value::Binary(
                STANDARD
                    .decode(text)
                    .unwrap_or_else(|_| text.as_bytes().to_vec()),
            )),
            other => fail(other, "Vec<u8>"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
