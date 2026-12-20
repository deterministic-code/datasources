use super::fail;
use datasources::{DatasourceError, Result, TypeConverter, Value};
use uuid::Uuid;

fn uuid_of(bytes: &[u8]) -> Result<Uuid> {
    Uuid::from_slice(bytes).or_else(|_| {
        std::str::from_utf8(bytes)
            .map_err(|e| DatasourceError::message(e.to_string()))
            .and_then(|text| {
                Uuid::parse_str(text).map_err(|e| DatasourceError::message(e.to_string()))
            })
    })
}

pub struct BinaryToGuidConverter;
impl TypeConverter<Value, Value> for BinaryToGuidConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Binary(bytes) => Ok(Value::Uuid(uuid_of(bytes)?)),
            other => fail(other, "Uuid"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
