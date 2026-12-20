mod datetime_converter;
mod string_to_guid_converter;
mod binary_to_guid_converter;
mod guid_to_string_converter;
mod iso_text_to_mysql_stamp_converter;
mod string_to_binary_converter;
mod long_to_bool_converter;
mod bool_to_long_converter;
mod string_to_date_time_converter;
mod date_time_to_string_converter;
mod long_to_decimal_converter;
mod float_to_decimal_converter;
mod string_to_decimal_converter;
mod decimal_to_string_converter;
mod long_to_float_converter;
mod decimal_to_float_converter;
mod string_to_float_converter;
mod long_to_string_converter;
mod string_to_int_converter;
mod float_to_int_converter;
mod decimal_to_int_converter;
mod string_to_long_converter;
mod float_to_long_converter;
mod decimal_to_long_converter;

pub use datetime_converter::DateTimeConverter;
pub use string_to_guid_converter::StringToGuidConverter;
pub use binary_to_guid_converter::BinaryToGuidConverter;
pub use guid_to_string_converter::GuidToStringConverter;
pub use long_to_bool_converter::LongToBoolConverter;
pub use bool_to_long_converter::BoolToLongConverter;
pub use string_to_date_time_converter::StringToDateTimeConverter;
pub use date_time_to_string_converter::DateTimeToStringConverter;
pub use iso_text_to_mysql_stamp_converter::IsoTextToMysqlStampConverter;
pub use string_to_binary_converter::StringToBinaryConverter;
pub use long_to_decimal_converter::LongToDecimalConverter;
pub use float_to_decimal_converter::FloatToDecimalConverter;
pub use string_to_decimal_converter::StringToDecimalConverter;
pub use decimal_to_string_converter::DecimalToStringConverter;
pub use long_to_float_converter::LongToFloatConverter;
pub use decimal_to_float_converter::DecimalToFloatConverter;
pub use string_to_float_converter::StringToFloatConverter;
pub use long_to_string_converter::LongToStringConverter;
pub use string_to_int_converter::StringToIntConverter;
pub use float_to_int_converter::FloatToIntConverter;
pub use decimal_to_int_converter::DecimalToIntConverter;
pub use string_to_long_converter::StringToLongConverter;
pub use float_to_long_converter::FloatToLongConverter;
pub use decimal_to_long_converter::DecimalToLongConverter;

use datasources::{
    cell_converter, row_type_converters_from, DatasourceError, Result, RowTypeConverters,
    TypeConverter, Value,
};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use std::str::FromStr;
use std::sync::OnceLock;

pub fn row_type_converters() -> RowTypeConverters {
    row_type_converters_from(catalog())
}

fn catalog() -> Vec<(
    &'static str,
    &'static str,
    Box<dyn TypeConverter<Value, Value> + Send + Sync>,
)> {
    vec![
        ("String", "Uuid", Box::new(StringToGuidConverter)),
        ("Vec<u8>", "Uuid", Box::new(BinaryToGuidConverter)),
        ("Uuid", "String", Box::new(GuidToStringConverter)),
        ("i64", "bool", Box::new(LongToBoolConverter)),
        ("bool", "i64", Box::new(BoolToLongConverter)),
        ("String", "Vec<u8>", Box::new(StringToBinaryConverter)),
        ("String", "DateTime<Utc>", Box::new(StringToDateTimeConverter)),
        ("DateTime<Utc>", "String", Box::new(DateTimeToStringConverter)),
        ("String", "String", Box::new(IsoTextToMysqlStampConverter)),
        ("i64", "Decimal", Box::new(LongToDecimalConverter)),
        ("f64", "Decimal", Box::new(FloatToDecimalConverter)),
        ("String", "Decimal", Box::new(StringToDecimalConverter)),
        ("Decimal", "String", Box::new(DecimalToStringConverter)),
        ("i64", "f64", Box::new(LongToFloatConverter)),
        ("Decimal", "f64", Box::new(DecimalToFloatConverter)),
        ("String", "f64", Box::new(StringToFloatConverter)),
        ("i64", "String", Box::new(LongToStringConverter)),
        ("String", "i32", Box::new(StringToIntConverter)),
        ("f64", "i32", Box::new(FloatToIntConverter)),
        ("Decimal", "i32", Box::new(DecimalToIntConverter)),
        ("String", "i64", Box::new(StringToLongConverter)),
        ("f64", "i64", Box::new(FloatToLongConverter)),
        ("Decimal", "i64", Box::new(DecimalToLongConverter)),
    ]
}

fn catalog_map() -> &'static RowTypeConverters {
    static CATALOG: OnceLock<RowTypeConverters> = OnceLock::new();
    CATALOG.get_or_init(row_type_converters)
}

pub fn reverse(value: &Value) -> Value {
    let key = match value {
        Value::Bool(_) => ("bool", "i64"),
        Value::DateTime(_) => ("DateTime<Utc>", "String"),
        Value::Text(_) => ("String", "String"),
        Value::Uuid(_) => ("Uuid", "String"),
        Value::Decimal(_) => ("Decimal", "String"),
        _ => return value.clone(),
    };
    cell_converter(catalog_map(), key.0, key.1)
        .and_then(|converter| converter.convert(value).ok())
        .unwrap_or_else(|| value.clone())
}

pub(crate) fn fail(from: &Value, dest: &str) -> Result<Value> {
    Err(DatasourceError::message(format!(
        "Cannot convert {from:?} to {dest}"
    )))
}

pub(crate) fn integer_of(number: Decimal) -> Result<i64> {
    if number != number.trunc() {
        return Err(DatasourceError::message("is not a long"));
    }
    number
        .to_i64()
        .ok_or_else(|| DatasourceError::message("is not a long"))
}

pub(crate) fn integer_text(text: &str) -> Result<i64> {
    integer_of(Decimal::from_str(text).map_err(|_| DatasourceError::message("is not a long"))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_catalog() {
        let catalog = row_type_converters();
        assert!(cell_converter(&catalog, "String", "Uuid").is_some());
        assert!(cell_converter(&catalog, "Vec<u8>", "Uuid").is_some());
        assert!(cell_converter(&catalog, "Uuid", "String").is_some());
        assert!(cell_converter(&catalog, "i64", "bool").is_some());
        assert!(cell_converter(&catalog, "String", "String").is_some());
        assert!(cell_converter(&catalog, "Uuid", "Uuid").is_none());
    }
}
