use crate::converters::assign::AssignCells;
use crate::converters::type_converter::TypeConverter;
use crate::datasource_error::DatasourceError;
use crate::mappers::{IdentityMapper, Mapper};
use crate::result::Result;
use crate::row::Row;
use crate::value::Value;
use chrono::{DateTime, Utc};
use facet::{Def, Facet, Field, HasFields, Partial, Peek, Shape, Type, UserType};
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::marker::PhantomData;
use uuid::Uuid;

pub trait SchemaObject: Facet<'static> + Clone + Default + Send + Sync + 'static {
    fn assign_from_row(&mut self, from: &Row, cells: AssignCells<'_>) -> Result<()> {
        *self = facet_from_row(from, cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> Row {
        facet_to_row(self)
    }

    fn nested_payload(&self, name: &str) -> Vec<Row> {
        let _ = name;
        Vec::new()
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<Row>) -> Result<()> {
        let _ = (name, rows);
        Ok(())
    }

    fn hydrate_payloads(&mut self, row: &Row) -> Result<()> {
        let _ = row;
        Ok(())
    }

    fn merge_payloads(&self, row: &mut Row) {
        let _ = row;
    }

    fn row_with_payloads(&self) -> Row {
        let mut row = self.reverse_to_row();
        self.merge_payloads(&mut row);
        row
    }
}

pub struct MetaDataRowTypeConverter<T = Row> {
    pub fields: HashMap<String, Box<dyn TypeConverter<Value, Value> + Send + Sync>>,
    references: Vec<String>,
    reference_columns: Box<dyn Mapper<String, String> + Send + Sync>,
    entity: PhantomData<T>,
}

impl<T> MetaDataRowTypeConverter<T> {
    pub fn new() -> Self {
        Self {
            fields: HashMap::new(),
            references: Vec::new(),
            reference_columns: Box::new(IdentityMapper::new()),
            entity: PhantomData,
        }
    }

    pub fn with_references(
        mut self,
        references: Vec<String>,
        columns: Box<dyn Mapper<String, String> + Send + Sync>,
    ) -> Self {
        self.references = references;
        self.reference_columns = columns;
        self
    }

    pub fn with_fields(
        mut self,
        fields: HashMap<String, Box<dyn TypeConverter<Value, Value> + Send + Sync>>,
    ) -> Self {
        self.fields.extend(fields);
        self
    }

    fn converted(&self, key: &str, value: &Value, reverse: bool) -> Result<Value> {
        match self.fields.get(key) {
            Some(field) if reverse => field.reverse_convert(value),
            Some(field) => field.convert(value),
            None => Ok(value.clone()),
        }
    }
}

impl Default for MetaDataRowTypeConverter<Row> {
    fn default() -> Self {
        Self::new()
    }
}

impl MetaDataRowTypeConverter<Row> {
    pub fn convert(&self, row: &Row) -> Result<Row> {
        TypeConverter::convert(self, row)
    }

    pub fn reverse_convert(&self, row: &Row) -> Result<Row> {
        TypeConverter::reverse_convert(self, row)
    }
}

impl TypeConverter<Row, Row> for MetaDataRowTypeConverter<Row> {
    fn convert_owned(&self, mut row: Row) -> Result<Row> {
        for (key, cell) in row.iter_mut() {
            if let Some(field) = self.fields.get(key) {
                *cell = field.convert(cell)?;
            }
        }
        Ok(row)
    }

    fn convert(&self, from: &Row) -> Result<Row> {
        from.iter()
            .map(|(key, value)| Ok((key.clone(), self.converted(key, value, false)?)))
            .collect()
    }

    fn reverse_convert(&self, to: &Row) -> Result<Row> {
        let mut row = Row::with_capacity(to.len());
        for (key, value) in to.iter() {
            let key = if self.references.iter().any(|name| name == key) {
                Mapper::map(self.reference_columns.as_ref(), key.clone())
            } else {
                key.clone()
            };
            row.insert(key.clone(), self.converted(&key, value, true)?);
        }
        Ok(row)
    }
}

impl<T: SchemaObject> TypeConverter<T, Row> for MetaDataRowTypeConverter<T> {
    fn convert(&self, from: &Row) -> Result<T> {
        let mut target = T::default();
        target.assign_from_row(from, &|key, value| self.converted(key, value, false))?;
        Ok(target)
    }

    fn reverse_convert(&self, to: &T) -> Result<Row> {
        let mut row = to.row_with_payloads();
        let keys: Vec<String> = row.keys().cloned().collect();
        for key in keys {
            if let Some(value) = row.get(&key).cloned() {
                row.insert(key.clone(), self.converted(&key, &value, true)?);
            }
        }
        Ok(row)
    }
}

fn facet_from_row<T: SchemaObject>(from: &Row, cells: AssignCells<'_>) -> Result<T> {
    let mut partial = Partial::alloc::<T>().map_err(reflect)?;
    for (index, field) in struct_fields(T::SHAPE)?.iter().enumerate() {
        if is_column(field.shape()) {
            partial = set_column(partial, index, field, from, cells)?;
        }
    }
    partial
        .build()
        .map_err(reflect)?
        .materialize()
        .map_err(|error| DatasourceError::message(error.to_string()))
}

fn facet_to_row<T: SchemaObject>(item: &T) -> Row {
    let mut row = Row::new();
    let Ok(st) = Peek::new(item).into_struct() else {
        return row;
    };
    for (field, peek) in st.fields() {
        if !is_column(peek.shape()) {
            continue;
        }
        if let Some(value) = value_from_peek(peek) {
            row.insert(field.name.to_string(), value);
        }
    }
    row
}

fn set_column<'a>(
    partial: Partial<'a>,
    index: usize,
    field: &Field,
    from: &Row,
    cells: AssignCells<'_>,
) -> Result<Partial<'a>> {
    let name = field.name;
    let shape = field.shape();
    if is_option(shape) {
        let inner = option_inner(shape)?;
        if is_binary(inner) {
            return set_nth(partial, index, crate::assign_binary_opt(from, name, cells)?);
        }
        return match inner.type_identifier {
            "i32" => set_nth(partial, index, crate::assign_i32_opt(from, name, cells)?),
            "i64" => set_nth(partial, index, crate::assign_i64_opt(from, name, cells)?),
            "u16" => set_nth(partial, index, crate::assign_u16_opt(from, name, cells)?),
            "u32" | "usize" => set_nth(partial, index, crate::assign_u32_opt(from, name, cells)?),
            "u64" => set_nth(partial, index, crate::assign_u64_opt(from, name, cells)?),
            "bool" => set_nth(partial, index, crate::assign_bool_opt(from, name, cells)?),
            "String" => set_nth(partial, index, crate::assign_string_opt(from, name, cells)?),
            "f64" | "f32" => set_nth(partial, index, crate::assign_f64_opt(from, name, cells)?),
            "Uuid" => set_nth(partial, index, crate::assign_uuid_opt(from, name, cells)?),
            "DateTime" | "DateTime<Utc>" => {
                set_nth(partial, index, crate::assign_datetime_opt(from, name, cells)?)
            }
            "Decimal" => set_nth(partial, index, crate::assign_decimal_opt(from, name, cells)?),
            _ => Ok(partial),
        };
    }
    if is_binary(shape) {
        return set_nth(partial, index, crate::assign_binary(from, name, cells)?);
    }
    match shape.type_identifier {
        "i32" => set_nth(partial, index, crate::assign_i32(from, name, cells)?),
        "i64" => set_nth(partial, index, crate::assign_i64(from, name, cells)?),
        "u16" => set_nth(partial, index, crate::assign_u16(from, name, cells)?),
        "u32" | "usize" => set_nth(partial, index, crate::assign_u32(from, name, cells)?),
        "u64" => set_nth(partial, index, crate::assign_u64(from, name, cells)?),
        "bool" => set_nth(partial, index, crate::assign_bool(from, name, cells)?),
        "String" => set_nth(partial, index, crate::assign_string(from, name, cells)?),
        "f64" | "f32" => set_nth(partial, index, crate::assign_f64(from, name, cells)?),
        "Uuid" => set_nth(partial, index, crate::assign_uuid(from, name, cells)?),
        "DateTime" | "DateTime<Utc>" => set_nth(partial, index, crate::assign_datetime(from, name, cells)?),
        "Decimal" => set_nth(partial, index, crate::assign_decimal(from, name, cells)?),
        _ => Ok(partial),
    }
}

fn set_nth<'a, U: Facet<'a>>(partial: Partial<'a>, index: usize, value: U) -> Result<Partial<'a>> {
    partial.set_nth_field(index, value).map_err(reflect)
}

fn value_from_peek(peek: Peek<'_, '_>) -> Option<Value> {
    if is_option(peek.shape()) {
        let option = peek.into_option().ok()?;
        return match option.value() {
            Some(inner) => value_from_peek(inner),
            None => Some(Value::Null),
        };
    }
    if is_binary(peek.shape()) {
        return peek.get::<Vec<u8>>().ok().cloned().map(Value::from);
    }
    match peek.shape().type_identifier {
        "i32" => peek.get::<i32>().ok().copied().map(Value::from),
        "i64" => peek.get::<i64>().ok().copied().map(Value::from),
        "u16" => peek.get::<u16>().ok().copied().map(Value::from),
        "u32" | "usize" => peek.get::<u32>().ok().copied().map(Value::from),
        "u64" => peek.get::<u64>().ok().copied().map(Value::from),
        "bool" => peek.get::<bool>().ok().copied().map(Value::from),
        "String" => peek.get::<String>().ok().cloned().map(Value::from),
        "f64" => peek.get::<f64>().ok().copied().map(Value::from),
        "f32" => peek.get::<f32>().ok().copied().map(|n| Value::from(n as f64)),
        "Uuid" => peek.get::<Uuid>().ok().copied().map(Value::from),
        "DateTime" | "DateTime<Utc>" => peek.get::<DateTime<Utc>>().ok().copied().map(Value::from),
        "Decimal" => peek.get::<Decimal>().ok().copied().map(Value::from),
        _ => None,
    }
}

fn is_binary(shape: &'static Shape) -> bool {
    matches!(shape.def, Def::List(list) if list.t.type_identifier == "u8")
}

fn reflect(error: impl std::fmt::Display) -> DatasourceError {
    DatasourceError::message(error.to_string())
}

pub(crate) fn struct_fields(shape: &'static Shape) -> Result<&'static [Field]> {
    match shape.ty {
        Type::User(UserType::Struct(st)) => Ok(st.fields),
        _ => Err(DatasourceError::message(format!(
            "{} is not a struct",
            shape.type_identifier
        ))),
    }
}

pub(crate) fn is_column(shape: &'static Shape) -> bool {
    let shape = if is_option(shape) {
        match option_inner(shape) {
            Ok(inner) => inner,
            Err(_) => return false,
        }
    } else {
        shape
    };
    match shape.def {
        Def::Map(_) | Def::Pointer(_) => false,
        Def::List(list) => list.t.type_identifier == "u8",
        _ => !matches!(shape.ty, Type::User(UserType::Struct(_))),
    }
}

fn is_option(shape: &'static Shape) -> bool {
    matches!(shape.def, Def::Option(_))
}

fn option_inner(shape: &'static Shape) -> Result<&'static Shape> {
    match shape.def {
        Def::Option(option) => Ok(option.t()),
        _ => Err(DatasourceError::message(format!(
            "{} is not an option",
            shape.type_identifier
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(pairs: &[(&str, Value)]) -> Row {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_string(), value.clone()))
            .collect()
    }

    #[test]
    fn copies_every_cell_on_a_row() {
        let converter = MetaDataRowTypeConverter::new();
        let row = record(&[
            ("id", Value::Int(1)),
            ("name", Value::from("ada")),
            ("extra", Value::from("no")),
        ]);
        assert_eq!(converter.convert(&row).unwrap(), row);
    }

    struct Stamp;

    impl TypeConverter<Value, Value> for Stamp {
        fn convert(&self, from: &Value) -> Result<Value> {
            Ok(match from {
                Value::Text(text) => Value::from(text.to_uppercase()),
                other => other.clone(),
            })
        }

        fn reverse_convert(&self, to: &Value) -> Result<Value> {
            Ok(to.clone())
        }
    }

    #[test]
    fn field_converter_rewrites_the_cell() {
        let converter = MetaDataRowTypeConverter::new().with_fields(HashMap::from([(
            "name".into(),
            Box::new(Stamp) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
        )]));
        let converted = converter
            .convert(&record(&[("name", Value::from("ada"))]))
            .unwrap();
        assert_eq!(converted.get("name"), Some(&Value::from("ADA")));
    }

    #[derive(Clone, Debug, PartialEq, Facet)]
    struct Card {
        uuid: uuid::Uuid,
        name: String,
    }

    impl Default for Card {
        fn default() -> Self {
            Self {
                uuid: uuid::Uuid::nil(),
                name: String::new(),
            }
        }
    }

    impl SchemaObject for Card {
        fn assign_from_row(&mut self, from: &Row, cells: AssignCells<'_>) -> Result<()> {
            self.uuid = crate::assign_uuid(from, "uuid", cells)?;
            self.name = crate::assign_string(from, "name", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("uuid".into(), Value::from(self.uuid));
            row.insert("name".into(), Value::from(self.name.clone()));
            row
        }
    }

    #[derive(Clone, Debug, PartialEq, Facet)]
    struct Flag {
        is_enabled: bool,
    }

    impl Default for Flag {
        fn default() -> Self {
            Self { is_enabled: false }
        }
    }

    impl SchemaObject for Flag {
        fn assign_from_row(&mut self, from: &Row, cells: AssignCells<'_>) -> Result<()> {
            self.is_enabled = crate::assign_bool(from, "is_enabled", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("is_enabled".into(), Value::from(self.is_enabled));
            row
        }
    }

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct Count {
        n: i64,
        code: String,
    }

    impl SchemaObject for Count {
        fn assign_from_row(&mut self, from: &Row, cells: AssignCells<'_>) -> Result<()> {
            self.n = crate::assign_i64(from, "n", cells)?;
            self.code = crate::assign_string(from, "code", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("n".into(), Value::from(self.n));
            row.insert("code".into(), Value::from(self.code.clone()));
            row
        }
    }

    #[test]
    fn leaves_integer_when_cell_is_text() {
        let converter = MetaDataRowTypeConverter::<Count>::new();
        let count = TypeConverter::<Count, Row>::convert(
            &converter,
            &record(&[("n", Value::from("007")), ("code", Value::from("007"))]),
        )
        .unwrap();
        assert_eq!(count.n, 0);
        assert_eq!(count.code, "007");
    }

    #[test]
    fn leaves_bool_when_cell_is_int() {
        let converter = MetaDataRowTypeConverter::<Flag>::new();
        let on = TypeConverter::<Flag, Row>::convert(
            &converter,
            &record(&[("is_enabled", Value::Int(1))]),
        )
        .unwrap();
        assert!(!on.is_enabled);
    }

    #[test]
    fn omitted_uuid_converts_to_nil() {
        let converter = MetaDataRowTypeConverter::<Card>::new();
        let card = TypeConverter::<Card, Row>::convert(
            &converter,
            &record(&[("name", Value::from("ada"))]),
        )
        .unwrap();
        assert!(card.uuid.is_nil());
        assert_eq!(card.name, "ada");
    }

    #[derive(Clone, Debug, PartialEq, Facet)]
    struct Score {
        rating: rust_decimal::Decimal,
        name: String,
    }

    impl Default for Score {
        fn default() -> Self {
            Self {
                rating: rust_decimal::Decimal::ZERO,
                name: String::new(),
            }
        }
    }

    impl SchemaObject for Score {
        fn assign_from_row(&mut self, from: &Row, cells: AssignCells<'_>) -> Result<()> {
            self.rating = crate::assign_decimal(from, "rating", cells)?;
            self.name = crate::assign_string(from, "name", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("rating".into(), Value::from(self.rating));
            row.insert("name".into(), Value::from(self.name.clone()));
            row
        }
    }

    #[test]
    fn omitted_decimal_converts_to_zero() {
        let converter = MetaDataRowTypeConverter::<Score>::new();
        let score = TypeConverter::<Score, Row>::convert(
            &converter,
            &record(&[("name", Value::from("ada"))]),
        )
        .unwrap();
        assert_eq!(score.rating, rust_decimal::Decimal::ZERO);
        assert_eq!(score.name, "ada");
    }

    #[test]
    fn leaves_decimal_when_cell_is_text() {
        let converter = MetaDataRowTypeConverter::<Score>::new();
        let score = TypeConverter::<Score, Row>::convert(
            &converter,
            &record(&[
                ("name", Value::from("ada")),
                ("rating", Value::from("10.5")),
            ]),
        )
        .unwrap();
        assert_eq!(score.rating, rust_decimal::Decimal::ZERO);
    }

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct Cell {
        id: i64,
        name: String,
        rating: rust_decimal::Decimal,
    }

    impl SchemaObject for Cell {}

    #[test]
    fn default_schema_object_round_trips_columns() {
        let converter = MetaDataRowTypeConverter::<Cell>::new();
        let cell = TypeConverter::<Cell, Row>::convert(
            &converter,
            &record(&[
                ("id", Value::Int(1)),
                ("name", Value::from("ada")),
                ("rating", Value::from(rust_decimal::Decimal::new(105, 1))),
            ]),
        )
        .unwrap();
        assert_eq!(cell.id, 1);
        assert_eq!(cell.name, "ada");
        assert_eq!(cell.rating, rust_decimal::Decimal::new(105, 1));
        let row = TypeConverter::<Cell, Row>::reverse_convert(&converter, &cell).unwrap();
        assert_eq!(row.get("id"), Some(&Value::Int(1)));
        assert_eq!(row.get("name"), Some(&Value::from("ada")));
        assert_eq!(row.get("rating"), Some(&Value::from(rust_decimal::Decimal::new(105, 1))));
    }
}
