use datasources::{Result, TypeConverter, Value};
use uuid::Uuid;

pub struct UuidConverter;

impl TypeConverter<Value, Value> for UuidConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        Ok(to_uuid(from).unwrap_or_else(|| from.clone()))
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to_text(to).unwrap_or_else(|| to.clone()))
    }
}

fn to_uuid(value: &Value) -> Option<Value> {
    match value {
        Value::Uuid(id) => Some(Value::Uuid(*id)),
        Value::Text(text) => Uuid::parse_str(text).ok().map(Value::Uuid),
        Value::Binary(bytes) if bytes.len() == 16 => Uuid::from_slice(bytes).ok().map(Value::Uuid),
        Value::Binary(bytes) => std::str::from_utf8(bytes)
            .ok()
            .and_then(|text| Uuid::parse_str(text.trim()).ok())
            .map(Value::Uuid),
        _ => None,
    }
}

fn to_text(value: &Value) -> Option<Value> {
    match value {
        Value::Uuid(id) => Some(Value::Text(id.to_string())),
        Value::Text(text) => Uuid::parse_str(text)
            .ok()
            .map(|id| Value::Text(id.to_string())),
        Value::Binary(bytes) if bytes.len() == 16 => Uuid::from_slice(bytes)
            .ok()
            .map(|id| Value::Text(id.to_string())),
        Value::Binary(bytes) => std::str::from_utf8(bytes)
            .ok()
            .and_then(|text| Uuid::parse_str(text.trim()).ok())
            .map(|id| Value::Text(id.to_string())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use datasources::Value;

    #[test]
    fn maps_uuid() {
        let converter = UuidConverter;
        let id = "550e8400-e29b-41d4-a716-446655440000";
        let uuid = Uuid::parse_str(id).unwrap();
        let as_uuid = Value::Uuid(uuid);
        let text = Value::from(id);
        assert_eq!(converter.convert(&Value::from(id)).unwrap(), as_uuid);
        assert_eq!(converter.convert(&Value::Uuid(uuid)).unwrap(), as_uuid);
        assert_eq!(
            converter
                .convert(&Value::Binary(uuid.as_bytes().to_vec()))
                .unwrap(),
            as_uuid
        );
        assert_eq!(
            converter
                .convert(&Value::Binary(id.as_bytes().to_vec()))
                .unwrap(),
            as_uuid
        );
        assert_eq!(converter.reverse_convert(&Value::Uuid(uuid)).unwrap(), text);
        assert_eq!(
            converter.convert(&Value::from("nope")).unwrap(),
            Value::from("nope")
        );
        assert_eq!(converter.convert(&Value::Int(1)).unwrap(), Value::Int(1));
        assert_eq!(
            converter.convert(&Value::Bool(true)).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            converter.reverse_convert(&Value::Bool(true)).unwrap(),
            Value::Bool(true)
        );
    }
}
