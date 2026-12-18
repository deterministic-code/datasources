mod binary_converter;
mod bool_converter;
mod datetime_converter;
mod decimal_converter;
mod float_converter;
mod integer_converter;
mod string_converter;
mod uuid_converter;

use datasources::{TypeConverter, Value};
use std::collections::HashMap;
use std::sync::OnceLock;

pub use binary_converter::BinaryConverter;
pub use bool_converter::BoolConverter;
pub use datetime_converter::DateTimeConverter;
pub use decimal_converter::DecimalConverter;
pub use float_converter::FloatConverter;
pub use integer_converter::IntegerConverter;
pub use string_converter::StringConverter;
pub use uuid_converter::UuidConverter;

fn catalog() -> Vec<(
    &'static str,
    Box<dyn TypeConverter<Value, Value> + Send + Sync>,
)> {
    vec![
        ("boolean", Box::new(BoolConverter)),
        ("datetime", Box::new(DateTimeConverter)),
        ("uuid", Box::new(UuidConverter)),
        ("decimal", Box::new(DecimalConverter)),
        ("float", Box::new(FloatConverter)),
        ("binary", Box::new(BinaryConverter)),
        ("integer", Box::new(IntegerConverter)),
        ("unsignedinteger", Box::new(IntegerConverter)),
        ("smallinteger", Box::new(IntegerConverter)),
        ("unsignedsmallinteger", Box::new(IntegerConverter)),
        ("biginteger", Box::new(IntegerConverter)),
        ("unsignedbiginteger", Box::new(IntegerConverter)),
        ("string", Box::new(StringConverter)),
    ]
}

pub fn row_type_converters() -> HashMap<String, Box<dyn TypeConverter<Value, Value> + Send + Sync>>
{
    catalog()
        .into_iter()
        .map(|(key, converter)| (key.to_string(), converter))
        .collect()
}

fn catalog_map() -> &'static HashMap<&'static str, Box<dyn TypeConverter<Value, Value> + Send + Sync>> {
    static CATALOG: OnceLock<HashMap<&'static str, Box<dyn TypeConverter<Value, Value> + Send + Sync>>> =
        OnceLock::new();
    CATALOG.get_or_init(|| catalog().into_iter().collect())
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn field(canonical: &str) -> Option<Box<dyn TypeConverter<Value, Value> + Send + Sync>> {
    catalog()
        .into_iter()
        .find(|(key, _)| *key == canonical)
        .map(|(_, converter)| converter)
}

pub fn reverse(value: &Value) -> Value {
    let key = match value {
        Value::Bool(_) => "boolean",
        Value::DateTime(_) => "datetime",
        Value::Text(text) if text.contains('T') && text.contains('-') => "datetime",
        Value::Uuid(_) => "uuid",
        Value::Decimal(_) => "decimal",
        Value::Binary(_) => "binary",
        _ => return value.clone(),
    };
    catalog_map()
        .get(key)
        .and_then(|converter| converter.reverse_convert(value).ok())
        .unwrap_or_else(|| value.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_catalog() {
        let catalog = row_type_converters();
        for key in [
            "boolean",
            "datetime",
            "uuid",
            "decimal",
            "float",
            "binary",
            "integer",
            "unsignedinteger",
            "smallinteger",
            "unsignedsmallinteger",
            "biginteger",
            "unsignedbiginteger",
            "string",
        ] {
            assert!(catalog.contains_key(key));
            assert!(field(key).is_some());
        }
        assert!(field("int").is_none());
    }

    #[test]
    fn row_converter_reverses_uuid_to_text() {
        use datasources::{Row, RowTypeConverter};
        use std::collections::HashMap;
        let id = uuid::Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
        let converter = RowTypeConverter::from(
            row_type_converters,
            &HashMap::from([("uuid".into(), "uuid".into())]),
        );
        let row = Row::from([("uuid".into(), Value::Uuid(id))]);
        assert_eq!(
            converter.reverse_convert(&row).unwrap()["uuid"],
            Value::from(id.to_string())
        );
    }
}
