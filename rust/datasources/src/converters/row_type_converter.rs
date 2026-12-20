use crate::converters::type_converter::TypeConverter;
use crate::converters::{cell_converter, RowTypeConverters};
use crate::mappers::{DeterministicTypeMapper, Mapper};
use crate::result::Result;
use crate::row::Row;
use crate::value::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

struct DestPlan {
    keys: Vec<String>,
    dests: Vec<String>,
    reverse: bool,
}

pub struct RowTypeConverter {
    converters: Arc<RowTypeConverters>,
    destinations: HashMap<String, String>,
    plan: Mutex<DestPlan>,
}

impl Clone for RowTypeConverter {
    fn clone(&self) -> Self {
        Self {
            converters: self.converters.clone(),
            destinations: self.destinations.clone(),
            plan: Mutex::new(DestPlan {
                keys: Vec::new(),
                dests: Vec::new(),
                reverse: false,
            }),
        }
    }
}

impl RowTypeConverter {
    pub fn new(converters: RowTypeConverters, destinations: HashMap<String, String>) -> Self {
        Self {
            converters: Arc::new(converters),
            destinations,
            plan: Mutex::new(DestPlan {
                keys: Vec::new(),
                dests: Vec::new(),
                reverse: false,
            }),
        }
    }

    pub fn from(catalog: RowTypeConverters, columns: &HashMap<String, String>) -> Self {
        let destinations = columns
            .iter()
            .map(|(name, spec)| (name.clone(), Self::destination_type(spec)))
            .collect();
        Self::new(catalog, destinations)
    }

    pub fn destination_type(spec: &str) -> String {
        let name = DeterministicTypeMapper::new().reverse_map(spec.to_string());
        if name.is_empty() {
            spec.to_string()
        } else {
            name
        }
    }

    pub fn source_type(value: &Value) -> Option<&'static str> {
        match value {
            Value::Bool(_) => Some("bool"),
            Value::Int(_) => Some("i64"),
            Value::Float(_) => Some("f64"),
            Value::Text(_) => Some("String"),
            Value::DateTime(_) => Some("DateTime<Utc>"),
            Value::Uuid(_) => Some("Uuid"),
            Value::Decimal(_) => Some("Decimal"),
            Value::Binary(_) => Some("Vec<u8>"),
            _ => None,
        }
    }

    pub fn destination_keys(&self) -> impl Iterator<Item = String> + '_ {
        self.destinations.keys().cloned()
    }

    pub fn reverse_cell(&self, property: &str, value: &Value) -> Result<Value> {
        let dest = self.write_destination(&self.destination(property));
        self.cell(&dest, value)
    }

    pub fn convert(&self, row: &Row) -> Result<Row> {
        TypeConverter::convert(self, row)
    }

    pub fn reverse_convert(&self, row: &Row) -> Result<Row> {
        TypeConverter::reverse_convert(self, row)
    }

    pub(crate) fn convert_named(
        &self,
        row: Row,
        names: Arc<Vec<String>>,
        identity: bool,
    ) -> Result<Row> {
        if identity && self.converters.is_empty() {
            return Ok(row);
        }
        let cells: Vec<Value> = if self.converters.is_empty() {
            row.into_values().collect()
        } else {
            let dests = self.destinations_for_names(names.as_slice(), false);
            row.into_values()
                .enumerate()
                .map(|(index, value)| self.cell(&dests[index], &value))
                .collect::<Result<Vec<_>>>()?
        };
        Ok(Row::from_shared_names(names, cells))
    }

    fn apply(&self, row: &Row, reverse: bool) -> Result<Row> {
        if self.converters.is_empty() {
            return Ok(row.clone());
        }
        let dests = self.destinations_for(row, reverse);
        row.iter()
            .enumerate()
            .map(|(index, (key, value))| Ok((key.clone(), self.cell(&dests[index], value)?)))
            .collect()
    }

    fn apply_owned(&self, mut row: Row, reverse: bool) -> Result<Row> {
        if self.converters.is_empty() {
            return Ok(row);
        }
        let dests = self.destinations_for(&row, reverse);
        for (index, (_, cell)) in row.iter_mut().enumerate() {
            *cell = self.cell(&dests[index], cell)?;
        }
        Ok(row)
    }

    fn cell(&self, dest: &str, value: &Value) -> Result<Value> {
        let Some(src) = Self::source_type(value) else {
            return Ok(value.clone());
        };
        match cell_converter(&self.converters, src, dest) {
            Some(converter) => converter.convert(value),
            None => Ok(value.clone()),
        }
    }

    fn destinations_for(&self, row: &Row, reverse: bool) -> Vec<String> {
        let keys: Vec<String> = row.keys().cloned().collect();
        self.destinations_for_names(&keys, reverse)
    }

    fn destinations_for_names(&self, keys: &[String], reverse: bool) -> Vec<String> {
        {
            let plan = self.plan.lock().unwrap_or_else(|err| err.into_inner());
            if plan.reverse == reverse && plan.keys == keys {
                return plan.dests.clone();
            }
        }
        let dests: Vec<String> = keys
            .iter()
            .map(|key| {
                let dest = self.destination(key);
                if reverse {
                    self.write_destination(&dest)
                } else {
                    dest
                }
            })
            .collect();
        let mut plan = self.plan.lock().unwrap_or_else(|err| err.into_inner());
        plan.keys = keys.to_vec();
        plan.dests = dests.clone();
        plan.reverse = reverse;
        dests
    }

    fn destination(&self, key: &str) -> String {
        if let Some(dest) = self.destinations.get(key) {
            return dest.clone();
        }
        let mut found = String::new();
        let mut length = 0;
        if !key.chars().next().is_some_and(char::is_uppercase) {
            return found;
        }
        for (name, dest) in &self.destinations {
            if name.len() <= length || key.len() <= name.len() {
                continue;
            }
            if !key.ends_with(name) {
                continue;
            }
            found = dest.clone();
            length = name.len();
        }
        found
    }

    fn write_destination(&self, dest: &str) -> String {
        let Some(from_dest) = self.converters.get(dest) else {
            return dest.to_string();
        };
        let mut write = None;
        for destination in from_dest.keys() {
            if cell_converter(&self.converters, destination, dest).is_none() {
                continue;
            }
            if write.is_some_and(|existing| existing != destination.as_str()) {
                return dest.to_string();
            }
            write = Some(destination.as_str());
        }
        write.unwrap_or(dest).to_string()
    }
}

impl TypeConverter<Row, Row> for RowTypeConverter {
    fn convert(&self, from: &Row) -> Result<Row> {
        self.apply(from, false)
    }

    fn reverse_convert(&self, to: &Row) -> Result<Row> {
        self.apply(to, true)
    }

    fn convert_owned(&self, row: Row) -> Result<Row> {
        self.apply_owned(row, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::converters::row_type_converters_from;
    use crate::value::Value;

    fn record(pairs: &[(&str, Value)]) -> Row {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect()
    }

    fn catalog(
        entries: Vec<(
            &'static str,
            &'static str,
            Box<dyn TypeConverter<Value, Value> + Send + Sync>,
        )>,
    ) -> RowTypeConverters {
        row_type_converters_from(entries)
    }

    #[test]
    fn type_converter_round_trips_rows() {
        let converter = RowTypeConverter::from(HashMap::new(), &HashMap::new());
        let row = record(&[("id", Value::Int(7)), ("name", Value::from("ada"))]);
        let dest = converter.convert(&row).unwrap();
        assert_eq!(dest, row);
        assert_eq!(converter.reverse_convert(&dest).unwrap(), row);
    }

    struct OnlyOne;

    impl TypeConverter<Value, Value> for OnlyOne {
        fn convert(&self, from: &Value) -> Result<Value> {
            Ok(match from {
                Value::Int(number) => Value::Bool(*number == 1),
                other => other.clone(),
            })
        }

        fn reverse_convert(&self, to: &Value) -> Result<Value> {
            Ok(to.clone())
        }
    }

    #[test]
    fn from_binds_catalog_key_to_field() {
        let converter = RowTypeConverter::from(
            catalog(vec![(
                "i64",
                "u32",
                Box::new(OnlyOne) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
            )]),
            &HashMap::from([("id".into(), "unsignedinteger".into())]),
        );
        assert_eq!(
            converter.convert(&record(&[("id", Value::Int(1))])).unwrap()["id"],
            Value::Bool(true)
        );
        assert_eq!(
            converter.convert(&record(&[("name", Value::from("9"))])).unwrap()["name"],
            Value::from("9")
        );
    }

    struct BoolToLong;

    impl TypeConverter<Value, Value> for BoolToLong {
        fn convert(&self, from: &Value) -> Result<Value> {
            match from {
                Value::Bool(flag) => Ok(Value::Int(if *flag { 1 } else { 0 })),
                other => Err(crate::DatasourceError::message(format!(
                    "Cannot convert {other:?} to i64"
                ))),
            }
        }

        fn reverse_convert(&self, to: &Value) -> Result<Value> {
            Ok(to.clone())
        }
    }

    struct TextToStamp;

    impl TypeConverter<Value, Value> for TextToStamp {
        fn convert(&self, from: &Value) -> Result<Value> {
            match from {
                Value::Text(_) => Ok(Value::from("converted")),
                other => Ok(other.clone()),
            }
        }

        fn reverse_convert(&self, to: &Value) -> Result<Value> {
            Ok(to.clone())
        }
    }

    #[test]
    fn converts_join_alias_using_property_destination() {
        let converter = RowTypeConverter::new(
            catalog(vec![(
                "String",
                "stamp",
                Box::new(TextToStamp) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
            )]),
            HashMap::from([("created".into(), "stamp".into())]),
        );
        let converted = converter
            .convert(&record(&[
                ("created", Value::from("opened")),
                ("Addresscreated", Value::from("opened")),
                ("contactId", Value::from("1")),
            ]))
            .unwrap();
        assert_eq!(converted["created"], Value::from("converted"));
        assert_eq!(converted["Addresscreated"], Value::from("converted"));
        assert_eq!(converted["contactId"], Value::from("1"));
    }

    #[test]
    fn reverse_convert_uses_unique_catalog_destination() {
        let converter = RowTypeConverter::from(
            catalog(vec![
                (
                    "bool",
                    "i64",
                    Box::new(BoolToLong) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
                ),
                (
                    "i64",
                    "bool",
                    Box::new(OnlyOne) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
                ),
            ]),
            &HashMap::from([("flag".into(), "bool".into())]),
        );
        assert_eq!(
            converter
                .reverse_convert(&record(&[("flag", Value::Bool(true))]))
                .unwrap()["flag"],
            Value::Int(1)
        );
    }

    #[test]
    fn reverse_convert_stays_identity_when_catalog_has_several_destinations() {
        let converter = RowTypeConverter::from(
            catalog(vec![
                (
                    "bool",
                    "i64",
                    Box::new(BoolToLong) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
                ),
                (
                    "bool",
                    "String",
                    Box::new(BoolToLong) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
                ),
            ]),
            &HashMap::from([("flag".into(), "bool".into())]),
        );
        assert_eq!(
            converter
                .reverse_convert(&record(&[("flag", Value::Bool(true))]))
                .unwrap()["flag"],
            Value::Bool(true)
        );
    }
}
