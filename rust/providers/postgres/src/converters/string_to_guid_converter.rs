use super::fail;
use datasources::{Result, TypeConverter, Value};
use uuid::Uuid;

pub struct StringToGuidConverter;
impl TypeConverter<Value, Value> for StringToGuidConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        match from {
            Value::Text(text) => Ok(Value::Uuid(Uuid::parse_str(text).map_err(|e| {
                datasources::DatasourceError::message(e.to_string())
            })?)),
            other => fail(other, "Uuid"),
        }
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}
