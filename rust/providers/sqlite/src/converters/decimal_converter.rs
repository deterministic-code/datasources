use datasources::{Result, TypeConverter, Value};
use rust_decimal::Decimal;
use std::str::FromStr;

pub struct DecimalConverter;

impl TypeConverter<Value, Value> for DecimalConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        Ok(number(from).unwrap_or_else(|| from.clone()))
    }

    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(number(to).map(text).unwrap_or_else(|| to.clone()))
    }
}

fn number(value: &Value) -> Option<Value> {
    match value {
        Value::Int(n) => Some(Value::Decimal(Decimal::from(*n))),
        Value::Float(n) => Decimal::from_f64_retain(*n).map(Value::Decimal),
        Value::Decimal(n) => Some(Value::Decimal(*n)),
        Value::Text(body) => Decimal::from_str(body).ok().map(Value::Decimal),
        _ => None,
    }
}

fn text(value: Value) -> Value {
    match value {
        Value::Decimal(number) => Value::Text(number.normalize().to_string()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use datasources::Value;

    fn dec(text: &str) -> Value {
        Value::Decimal(text.parse().unwrap())
    }

    #[test]
    fn maps_decimal() {
        let converter = DecimalConverter;
        assert_eq!(converter.convert(&Value::Int(7)).unwrap(), dec("7"));
        assert_eq!(converter.convert(&Value::Float(10.5)).unwrap(), dec("10.5"));
        assert_eq!(converter.convert(&Value::from("10.5")).unwrap(), dec("10.5"));
        assert_eq!(converter.convert(&Value::from("10.50")).unwrap(), dec("10.50"));
        assert_eq!(
            converter.convert(&Value::from("10.50000000000000")).unwrap(),
            dec("10.50000000000000")
        );
        assert_eq!(converter.convert(&Value::Int(0)).unwrap(), dec("0"));
        assert_eq!(converter.convert(&Value::from("0.00")).unwrap(), dec("0.00"));
        assert_eq!(
            converter
                .reverse_convert(&Value::Decimal("10.5".parse().unwrap()))
                .unwrap(),
            Value::from("10.5")
        );
        assert_eq!(
            converter.convert(&Value::from("nope")).unwrap(),
            Value::from("nope")
        );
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
