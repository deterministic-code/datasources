mod change_casing_converter;
mod default_value_converter;
mod empty_default_value_converter;
mod mapping;
mod metadata_row_type_converter;
mod pluralizer_converter;
mod regex_converter;
mod replace_converter;
mod row_type_converter;
mod spec_field;
mod to_lower_case_converter;
mod to_upper_case_converter;
mod type_converter;

pub use change_casing_converter::{Casing, ChangeCasingConverter};
pub use default_value_converter::DefaultValueConverter;
pub use empty_default_value_converter::{
    EmptyDefaultValueConverter, EMPTY_DEFAULT_VALUE_CONVERTER,
};
pub use mapping::Mapping;
pub use metadata_row_type_converter::{MetaDataRowTypeConverter, SchemaObject};
pub(crate) use metadata_row_type_converter::{
    is_column, peek_value, reflect, set_changed_field, set_field, set_value, struct_fields,
};
pub use pluralizer_converter::PluralizerConverter;
pub use regex_converter::RegexConverter;
pub use replace_converter::ReplaceConverter;
pub use row_type_converter::RowTypeConverter;
pub use spec_field::{FieldSize, SpecField};
pub use to_lower_case_converter::ToLowerCaseConverter;
pub use to_upper_case_converter::ToUpperCaseConverter;
pub use type_converter::TypeConverter;
use crate::value::Value;
use std::collections::HashMap;

pub type CellTypeConverter = Box<dyn TypeConverter<Value, Value> + Send + Sync>;
pub type RowTypeConverters = HashMap<String, HashMap<String, CellTypeConverter>>;

pub fn row_type_converters_from(
    entries: impl IntoIterator<Item = (&'static str, &'static str, CellTypeConverter)>,
) -> RowTypeConverters {
    let mut catalog = HashMap::new();
    for (source, dest, converter) in entries {
        catalog
            .entry(source.to_string())
            .or_insert_with(HashMap::new)
            .insert(dest.to_string(), converter);
    }
    catalog
}

pub fn cell_converter<'a>(
    catalog: &'a RowTypeConverters,
    source: &str,
    dest: &str,
) -> Option<&'a (dyn TypeConverter<Value, Value> + Send + Sync)> {
    catalog
        .get(source)
        .and_then(|inner| inner.get(dest))
        .map(|converter| converter.as_ref())
}
