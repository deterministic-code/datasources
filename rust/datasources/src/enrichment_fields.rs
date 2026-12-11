use crate::converters::{
    is_column, peek_value, reflect, set_changed_field, set_field, set_value, struct_fields,
    SchemaObject,
};
use crate::datasource_error::DatasourceError;
use crate::default_write_enrichment_strategy::{decode_rows, encode_rows};
use crate::result::Result;
use crate::row::Row;
use crate::value::Value;
use facet::{Def, Field, HasFields, Partial, Peek, Type, UserType};

pub fn payload_from_row(row: &Row, name: &str) -> Vec<Row> {
    decode_rows(row.get(name))
}

pub fn set_payload_on_row(row: &mut Row, name: &str, rows: Vec<Row>) {
    row.insert(name.to_string(), encode_rows(&rows));
}

pub fn payload_from_struct<T: SchemaObject>(item: &T, name: &str) -> Vec<Row> {
    let Ok(st) = Peek::new(item).into_struct() else {
        return Vec::new();
    };
    let Ok(field) = st.field_by_name(name) else {
        return Vec::new();
    };
    if let Ok(list) = field.into_list() {
        return list.iter().filter_map(row_from_peek).collect();
    }
    if let Ok(map) = field.into_map() {
        return map.iter().map(|(key, value)| row_from_map_entry(key, value)).collect();
    }
    match row_from_peek(unwrap_peek(field)) {
        Some(row) => vec![row],
        None => Vec::new(),
    }
}

pub fn cell_from_row(row: &Row, name: &str) -> Option<Value> {
    row.get(name).cloned()
}

pub fn set_cell_on_row(row: &mut Row, name: &str, value: Value) {
    row.insert(name.to_string(), value);
}

pub fn cell_from_struct<T: SchemaObject>(item: &T, name: &str) -> Option<Value> {
    let st = Peek::new(item).into_struct().ok()?;
    peek_value(st.field_by_name(name).ok()?)
}

pub fn set_cell_on_struct<T: SchemaObject>(item: &T, name: &str, cell: Value) -> Result<T> {
    let fields = struct_fields(T::SHAPE)?;
    let Some(field) = fields.iter().find(|field| field.name == name) else {
        return Ok(item.clone());
    };
    if !is_column(field.shape()) || cell == Value::Null {
        return Ok(item.clone());
    }
    let partial = Partial::alloc::<T>().map_err(reflect)?.set(item.clone()).map_err(reflect)?;
    let partial = set_changed_field(partial, name, &cell, field.shape())?;
    partial.build().map_err(reflect)?.materialize().map_err(reflect)
}

pub fn typed_list_from_struct<T: SchemaObject, R: SchemaObject>(item: &T, name: &str) -> Vec<R> {
    let Ok(st) = Peek::new(item).into_struct() else {
        return Vec::new();
    };
    let Ok(field) = st.field_by_name(name) else {
        return Vec::new();
    };
    let Ok(list) = field.into_list() else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|value| value.get::<R>().ok().cloned())
        .collect()
}

pub fn set_typed_list_on_struct<T: SchemaObject, R: SchemaObject>(
    item: &T,
    name: &str,
    items: Vec<R>,
) -> Result<T> {
    let st = Peek::new(item).into_struct().map_err(reflect)?;
    let fields = struct_fields(T::SHAPE)?;
    let mut partial = Partial::alloc::<T>().map_err(reflect)?;
    for (index, field) in fields.iter().enumerate() {
        partial = if field.name == name {
            let mut partial = partial
                .begin_field(field.name)
                .map_err(reflect)?
                .init_list_with_capacity(items.len())
                .map_err(reflect)?;
            for child in &items {
                partial = partial.begin_list_item().map_err(reflect)?;
                partial = partial.set(child.clone()).map_err(reflect)?;
                partial = partial.end().map_err(reflect)?;
            }
            partial.end().map_err(reflect)?
        } else {
            copy_field(partial, index, field.shape(), st.field(index).map_err(reflect)?)?
        };
    }
    partial.build().map_err(reflect)?.materialize().map_err(reflect)
}

pub fn set_one_on_struct<T: SchemaObject, R: SchemaObject>(item: &T, name: &str, related: R) -> Result<T> {
    let st = Peek::new(item).into_struct().map_err(reflect)?;
    let fields = struct_fields(T::SHAPE)?;
    let mut partial = Partial::alloc::<T>().map_err(reflect)?;
    for (index, field) in fields.iter().enumerate() {
        partial = if field.name == name {
            partial
                .begin_field(field.name)
                .map_err(reflect)?
                .set(related.clone())
                .map_err(reflect)?
                .end()
                .map_err(reflect)?
        } else {
            copy_field(partial, index, field.shape(), st.field(index).map_err(reflect)?)?
        };
    }
    partial.build().map_err(reflect)?.materialize().map_err(reflect)
}

pub(crate) fn hydrate_nested_payloads<T: SchemaObject>(item: &mut T, row: &Row) -> Result<()> {
    for field in struct_fields(T::SHAPE)? {
        if is_column(field.shape()) || !matches!(field.shape().def, Def::List(_) | Def::Map(_)) {
            continue;
        }
        if let Some(cell) = row.get(field.name) {
            *item = set_payload_on_struct(item, field.name, decode_rows(Some(cell)))?;
        }
    }
    Ok(())
}

pub fn set_payload_on_struct<T: SchemaObject>(item: &T, name: &str, rows: Vec<Row>) -> Result<T> {
    let st = Peek::new(item).into_struct().map_err(reflect)?;
    let fields = struct_fields(T::SHAPE)?;
    let mut partial = Partial::alloc::<T>().map_err(reflect)?;
    for (index, field) in fields.iter().enumerate() {
        partial = if field.name == name {
            let partial = partial.begin_field(field.name).map_err(reflect)?;
            set_destination(partial, field.shape(), rows.clone())?.end().map_err(reflect)?
        } else {
            copy_field(partial, index, field.shape(), st.field(index).map_err(reflect)?)?
        };
    }
    partial.build().map_err(reflect)?.materialize().map_err(reflect)
}

fn row_from_map_entry(key: Peek<'_, '_>, value: Peek<'_, '_>) -> Row {
    let mut row = Row::new();
    if let Some(cell) = peek_value(key) {
        row.insert("key".into(), cell);
    }
    if let Some(cell) = peek_value(value) {
        row.insert("value".into(), cell);
    } else if let Some(fields) = row_from_peek(value) {
        for (name, cell) in fields {
            row.insert(name, cell);
        }
    }
    row
}

fn row_from_peek(value: Peek<'_, '_>) -> Option<Row> {
    let st = value.into_struct().ok()?;
    let mut row = Row::new();
    for (field, cell) in st.fields() {
        if is_column(field.shape()) {
            if let Some(value) = peek_value(cell).filter(|value| *value != Value::Null) {
                row.insert(field.name.to_string(), value);
            }
            continue;
        }
        let nested = payload_from_peek(cell);
        if !nested.is_empty() {
            row.insert(field.name.to_string(), encode_rows(&nested));
        }
    }
    Some(row)
}

fn copy_field<'a>(
    partial: Partial<'a>,
    index: usize,
    shape: &'static facet::Shape,
    value: Peek<'_, '_>,
) -> Result<Partial<'a>> {
    let partial = partial.begin_nth_field(index).map_err(reflect)?;
    let partial = if is_column(shape) {
        match peek_value(value) {
            Some(cell) if cell != Value::Null => write_some(partial, shape, &cell)?,
            _ if shape.type_identifier.contains("DateTime") => {
                set_value(partial, &Value::DateTime(chrono::DateTime::<chrono::Utc>::default()), shape, true)?
            }
            _ if shape.type_identifier.contains("Uuid") => {
                set_value(partial, &Value::Uuid(uuid::Uuid::nil()), shape, true)?
            }
            _ if shape.type_identifier.contains("Decimal") => {
                set_value(partial, &Value::Decimal(rust_decimal::Decimal::ZERO), shape, true)?
            }
            _ => partial.set_default().map_err(reflect)?,
        }
    } else {
        set_destination(partial, shape, payload_from_peek(value))?
    };
    partial.end().map_err(reflect)
}

fn write_some<'a>(
    partial: Partial<'a>,
    shape: &'static facet::Shape,
    cell: &Value,
) -> Result<Partial<'a>> {
    match shape.def {
        Def::Option(option) => set_value(
            partial.begin_some().map_err(reflect)?,
            cell,
            option.t(),
            true,
        )?
        .end()
        .map_err(reflect),
        _ => set_value(partial, cell, shape, true),
    }
}

fn unwrap_peek<'mem, 'facet>(value: Peek<'mem, 'facet>) -> Peek<'mem, 'facet> {
    if let Ok(option) = value.into_option() {
        return match option.value() {
            Some(inner) => unwrap_peek(inner),
            None => value,
        };
    }
    if let Ok(pointer) = value.into_pointer() {
        if let Some(inner) = pointer.borrow_inner() {
            return unwrap_peek(inner);
        }
    }
    value
}

pub(crate) fn nested_rows_from_peek(value: Peek<'_, '_>) -> Vec<Row> {
    payload_from_peek(value)
}

fn payload_from_peek(value: Peek<'_, '_>) -> Vec<Row> {
    let value = unwrap_peek(value);
    if let Ok(list) = value.into_list() {
        return list.iter().filter_map(row_from_peek).collect();
    }
    if let Ok(map) = value.into_map() {
        return map.iter().map(|(key, value)| row_from_map_entry(key, value)).collect();
    }
    match row_from_peek(value) {
        Some(row) => vec![row],
        None => Vec::new(),
    }
}

fn set_destination<'a>(
    partial: Partial<'a>,
    shape: &'static facet::Shape,
    rows: Vec<Row>,
) -> Result<Partial<'a>> {
    match shape.def {
        Def::List(list) => set_list(partial, list.t(), rows),
        Def::Map(map) => set_map(partial, map.v(), rows),
        Def::Option(option) => {
            if rows.is_empty() {
                return Ok(partial.set_default().map_err(reflect)?);
            }
            set_destination(partial.begin_some().map_err(reflect)?, option.t(), rows)?
                .end()
                .map_err(reflect)
        }
        Def::Pointer(pointer) => {
            let inner = pointer.pointee().ok_or_else(|| {
                DatasourceError::message(format!("{} has no pointee", shape.type_identifier))
            })?;
            set_destination(partial.begin_smart_ptr().map_err(reflect)?, inner, rows)?
                .end()
                .map_err(reflect)
        }
        _ if matches!(shape.ty, Type::User(UserType::Struct(_))) => {
            set_struct_from_rows(partial, shape, rows)
        }
        _ => Ok(partial.set_default().map_err(reflect)?),
    }
}

fn set_struct_from_rows<'a>(
    partial: Partial<'a>,
    shape: &'static facet::Shape,
    rows: Vec<Row>,
) -> Result<Partial<'a>> {
    let Some(row) = rows.first() else {
        return Ok(partial.set_default().map_err(reflect)?);
    };
    let mut partial = partial;
    for (index, field) in struct_fields(shape)?.iter().enumerate() {
        partial = set_row_field(partial, index, field, row.get(field.name))?;
    }
    Ok(partial)
}

fn set_list<'a>(
    partial: Partial<'a>,
    child: &'static facet::Shape,
    rows: Vec<Row>,
) -> Result<Partial<'a>> {
    let mut partial = partial.init_list_with_capacity(rows.len()).map_err(reflect)?;
    let fields = match child.ty {
        Type::User(UserType::Struct(_)) => struct_fields(child)?,
        _ => &[],
    };
    for row in rows {
        partial = partial.begin_list_item().map_err(reflect)?;
        if fields.is_empty() {
            if let Some(Value::Text(text)) = row.values().next() {
                partial = partial.set(text.clone()).map_err(reflect)?;
            } else {
                partial = partial.set_default().map_err(reflect)?;
            }
        } else {
            for (index, field) in fields.iter().enumerate() {
                partial = set_row_field(partial, index, field, row.get(field.name))?;
            }
        }
        partial = partial.end().map_err(reflect)?;
    }
    Ok(partial)
}

fn set_map<'a>(
    partial: Partial<'a>,
    value: &'static facet::Shape,
    rows: Vec<Row>,
) -> Result<Partial<'a>> {
    let mut partial = partial.init_map().map_err(reflect)?;
    for row in rows {
        let key = row
            .get("key")
            .or_else(|| row.get("Key"))
            .map(Value::wire_text)
            .unwrap_or_default();
        partial = partial.set_key(key).map_err(reflect)?;
        partial = if is_column(value) {
            let cell = row
                .get("value")
                .or_else(|| row.get("Value"))
                .map(Value::wire_text)
                .unwrap_or_default();
            partial.set_value(cell).map_err(reflect)?
        } else {
            set_map_value(partial.begin_value().map_err(reflect)?, value, &row)?
                .end()
                .map_err(reflect)?
        };
    }
    Ok(partial)
}

fn set_row_field<'a>(
    partial: Partial<'a>,
    index: usize,
    field: &Field,
    cell: Option<&Value>,
) -> Result<Partial<'a>> {
    match (is_column(field.shape()), cell) {
        (true, Some(cell)) if *cell != Value::Null => {
            set_field(partial, field.name, cell, field.shape(), true)
        }
        (true, _) if field.shape().type_identifier.contains("DateTime") => set_field(
            partial,
            field.name,
            &Value::DateTime(chrono::DateTime::<chrono::Utc>::default()),
            field.shape(),
            true,
        ),
        (true, _) if field.shape().type_identifier.contains("Uuid") => set_field(
            partial,
            field.name,
            &Value::Uuid(uuid::Uuid::nil()),
            field.shape(),
            true,
        ),
        (true, _) if field.shape().type_identifier.contains("Decimal") => set_field(
            partial,
            field.name,
            &Value::Decimal(rust_decimal::Decimal::ZERO),
            field.shape(),
            true,
        ),
        (false, Some(cell)) => set_destination(
            partial.begin_field(field.name).map_err(reflect)?,
            field.shape(),
            decode_rows(Some(cell)),
        )?
        .end()
        .map_err(reflect),
        _ => partial.set_nth_field_to_default(index).map_err(reflect),
    }
}

fn set_map_value<'a>(
    mut partial: Partial<'a>,
    value: &'static facet::Shape,
    row: &Row,
) -> Result<Partial<'a>> {
    for (index, field) in struct_fields(value)?.iter().enumerate() {
        partial = set_row_field(partial, index, field, row.get(field.name))?;
    }
    Ok(partial)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::converters::SchemaObject;
    use crate::entity::Entity;
    use facet::Facet;

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct Kid {
        id: i64,
        label: String,
        extra: Option<String>,
    }

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct Pref {
        locale: String,
        timezone: String,
    }

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct House {
        id: i64,
        kids: Vec<Kid>,
        settings: std::collections::HashMap<String, String>,
        prefs: std::collections::HashMap<String, Pref>,
    }

    impl SchemaObject for Kid {}
    impl SchemaObject for Pref {}
    impl SchemaObject for House {}

    #[derive(Clone, Debug, PartialEq, Facet)]
    struct Tagged {
        uuid: uuid::Uuid,
        label: String,
    }

    impl Default for Tagged {
        fn default() -> Self {
            Self {
                uuid: uuid::Uuid::nil(),
                label: String::new(),
            }
        }
    }

    impl SchemaObject for Tagged {}

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct Album {
        tags: Vec<Tagged>,
    }

    impl SchemaObject for Album {}

    #[test]
    fn struct_payload_round_trips_list() {
        let house = House {
            id: 1,
            kids: vec![Kid {
                id: 2,
                label: "a".into(),
                extra: None,
            }],
            ..House::default()
        };
        let rows = payload_from_struct(&house, "kids");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("label"), Some(&Value::from("a")));
        let copied = set_payload_on_struct(&House::default(), "kids", rows).unwrap();
        assert_eq!(copied.kids[0].label, "a");
        assert_eq!(copied.kids[0].id, 2);
    }

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct PlayUserRow {
        id: i64,
        user_id: i64,
        settings: std::collections::HashMap<String, String>,
        events: Vec<Kid>,
    }

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct PlayRow {
        id: i64,
        users: Vec<PlayUserRow>,
        user_events: Vec<Kid>,
    }

    impl SchemaObject for PlayUserRow {}
    impl SchemaObject for PlayRow {}

    #[test]
    fn struct_payload_keeps_nested_list_and_map_on_a_list_child() {
        let play = PlayRow {
            id: 1,
            users: vec![PlayUserRow {
                id: 2,
                user_id: 9,
                settings: std::collections::HashMap::from([("theme".into(), "dark".into())]),
                events: vec![Kid {
                    id: 3,
                    label: "join".into(),
                    extra: None,
                }],
            }],
            user_events: vec![Kid {
                id: 3,
                label: "join".into(),
                extra: None,
            }],
        };
        let rows = payload_from_struct(&play, "users");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("id"), Some(&Value::from(2_i64)));
        let nested_events = crate::default_write_enrichment_strategy::decode_rows(rows[0].get("events"));
        assert_eq!(nested_events.len(), 1);
        assert_eq!(nested_events[0].get("id"), Some(&Value::from(3_i64)));
        let nested_settings = crate::default_write_enrichment_strategy::decode_rows(rows[0].get("settings"));
        assert_eq!(nested_settings.len(), 1);
        assert_eq!(nested_settings[0].get("key"), Some(&Value::from("theme")));
        let copied = set_payload_on_struct(&PlayRow::default(), "users", rows).unwrap();
        assert_eq!(copied.users[0].id, 2);
        assert_eq!(copied.users[0].events[0].id, 3);
        assert_eq!(copied.users[0].settings.get("theme").map(String::as_str), Some("dark"));
    }

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct Nested {
        parent: Option<Box<Kid>>,
    }

    impl SchemaObject for Nested {}

    #[test]
    fn struct_payload_round_trips_boxed_parent() {
        let nested = Nested {
            parent: Some(Box::new(Kid {
                id: 7,
                label: "root".into(),
                extra: None,
            })),
        };
        let rows = payload_from_struct(&nested, "parent");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("id"), Some(&Value::from(7_i64)));
        let copied = set_payload_on_struct(&Nested::default(), "parent", rows).unwrap();
        assert_eq!(copied.parent.as_deref().map(|kid| kid.id), Some(7));
        assert_eq!(copied.parent.as_deref().map(|kid| kid.label.as_str()), Some("root"));
    }

    #[test]
    fn omitted_uuid_on_list_child_is_nil() {
        let mut row = Row::new();
        row.insert("label".into(), Value::from("home"));
        let album = set_payload_on_struct(&Album::default(), "tags", vec![row]).unwrap();
        assert!(album.tags[0].uuid.is_nil());
        assert_eq!(album.tags[0].label, "home");
    }

    #[derive(Clone, Debug, PartialEq, Facet)]
    struct Play {
        id: i64,
        finished: Option<chrono::DateTime<chrono::Utc>>,
        states: Vec<Kid>,
    }

    impl Default for Play {
        fn default() -> Self {
            Self {
                id: 0,
                finished: None,
                states: vec![],
            }
        }
    }

    impl SchemaObject for Play {}

    #[test]
    fn list_fill_keeps_optional_datetime_on_the_parent() {
        use crate::entity::Entity;

        let finished = chrono::DateTime::parse_from_rfc3339("2026-11-12T02:10:13.828Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        let mut play = Play {
            id: 4,
            finished: Some(finished),
            ..Play::default()
        };
        play.set_related(
            "states",
            vec![Kid {
                id: 1,
                label: "open".into(),
                extra: None,
            }],
        )
        .unwrap();
        assert_eq!(play.id, 4);
        assert_eq!(play.finished, Some(finished));
        assert_eq!(play.states[0].label, "open");

        let mut open = Play {
            id: 4,
            ..Play::default()
        };
        open.set_related(
            "states",
            vec![Kid {
                id: 1,
                label: "open".into(),
                extra: None,
            }],
        )
        .unwrap();
        assert!(open.finished.is_none());
        assert_eq!(open.states[0].id, 1);
    }

    #[test]
    fn set_related_keeps_option_list_fields() {
        use crate::entity::Entity;

        let house = House {
            kids: vec![Kid {
                id: 2,
                label: "home".into(),
                extra: Some("Room 12".into()),
            }],
            ..House::default()
        };
        let collected = house.related::<Kid>("kids");
        assert_eq!(collected[0].extra.as_deref(), Some("Room 12"));
        let mut dest = House::default();
        dest.set_related("kids", collected).unwrap();
        assert_eq!(dest.kids[0].extra.as_deref(), Some("Room 12"));
        let enrichment = crate::Enrichment::new(
            "kids",
            "id",
            "house_id",
            None,
            crate::EnrichmentPropertyType::List,
        );
        let from_children = crate::create_enrichment_strategy::children::<House, Kid>(
            &enrichment,
            &house,
            crate::schema::Schema::empty(),
        )
            .unwrap();
        assert_eq!(from_children[0].extra.as_deref(), Some("Room 12"));
        dest
            .set_related(
                "kids",
                vec![Kid {
                    id: 2,
                    label: "home".into(),
                    extra: Some("Room 12".into()),
                }],
            )
            .unwrap();
        assert_eq!(dest.kids[0].extra.as_deref(), Some("Room 12"));
    }

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct Versioned {
        id: i64,
        version: Vec<u8>,
        kids: Vec<Kid>,
    }

    impl SchemaObject for Versioned {}

    #[test]
    fn hydrate_keeps_version_bytes_when_children_are_filled() {
        let row = Row::from([
            ("id".into(), Value::Int(7)),
            ("version".into(), Value::Binary(vec![9, 8, 7])),
            (
                "kids".into(),
                encode_rows(&[Row::from([
                    ("id".into(), Value::Int(3)),
                    ("label".into(), Value::from("ada")),
                ])]),
            ),
        ]);
        let mut item = Versioned::object_converter().convert(&row).unwrap();
        item.hydrate_from_row(&row).unwrap();
        assert_eq!(item.version, vec![9, 8, 7]);
        assert_eq!(item.kids.len(), 1);
        assert_eq!(item.kids[0].label, "ada");
    }

    #[test]
    fn struct_payload_round_trips_string_map() {
        let house = House {
            settings: std::collections::HashMap::from([("theme".into(), "dark".into())]),
            ..House::default()
        };
        let rows = payload_from_struct(&house, "settings");
        assert_eq!(rows[0].get("key"), Some(&Value::from("theme")));
        assert_eq!(rows[0].get("value"), Some(&Value::from("dark")));
        let copied = set_payload_on_struct(&House::default(), "settings", rows).unwrap();
        assert_eq!(copied.settings.get("theme"), Some(&"dark".to_string()));
    }

    #[test]
    fn struct_payload_keeps_leading_zeros_and_plus_on_string_map() {
        let house = House {
            settings: std::collections::HashMap::from([
                ("pad".into(), "007".into()),
                ("delta".into(), "+5".into()),
            ]),
            ..House::default()
        };
        let copied = set_payload_on_struct(
            &House::default(),
            "settings",
            payload_from_struct(&house, "settings"),
        )
        .unwrap();
        assert_eq!(copied.settings.get("pad"), Some(&"007".to_string()));
        assert_eq!(copied.settings.get("delta"), Some(&"+5".to_string()));
    }

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct SettingRow {
        id: i32,
        uuid: String,
        created: chrono::DateTime<chrono::Utc>,
        updated: chrono::DateTime<chrono::Utc>,
        version: Vec<u8>,
        contact_id: i32,
        name: String,
        value: String,
    }

    impl SchemaObject for SettingRow {}

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct PrefRow {
        id: i32,
        name: String,
        locale: String,
        timezone: String,
    }

    impl SchemaObject for PrefRow {}

    #[test]
    fn dictionary_rows_convert_to_child() {
        let house = House {
            settings: std::collections::HashMap::from([("theme".into(), "dark".into())]),
            prefs: std::collections::HashMap::from([(
                "home".into(),
                Pref {
                    locale: "en-GB".into(),
                    timezone: "Europe/London".into(),
                },
            )]),
            ..House::default()
        };
        let settings = crate::create_enrichment_strategy::children::<House, SettingRow>(
            &crate::Enrichment::new(
                "settings",
                "id",
                "contact_id",
                Some("value".into()),
                crate::EnrichmentPropertyType::Dictionary,
            )
            .with_dictionary_key("name"),
            &house,
            &setting_schema(),
        )
        .unwrap();
        assert_eq!(settings.len(), 1);
        assert_eq!(settings[0].name, "theme");
        assert_eq!(settings[0].value, "dark");
        let prefs = crate::create_enrichment_strategy::children::<House, Pref>(
            &crate::Enrichment::new(
                "prefs",
                "id",
                "contact_id",
                None,
                crate::EnrichmentPropertyType::Dictionary,
            )
            .with_dictionary_key("name"),
            &house,
            &pref_schema(),
        )
        .unwrap();
        assert_eq!(prefs.len(), 1);
        assert_eq!(prefs[0].locale, "en-GB");
        let prefs_rows = crate::create_enrichment_strategy::children::<House, PrefRow>(
            &crate::Enrichment::new(
                "prefs",
                "id",
                "contact_id",
                None,
                crate::EnrichmentPropertyType::Dictionary,
            )
            .with_dictionary_key("name"),
            &house,
            &pref_schema(),
        )
        .unwrap();
        assert_eq!(prefs_rows[0].name, "home");
        assert_eq!(prefs_rows[0].locale, "en-GB");
        assert_eq!(prefs_rows[0].id, 0);
        let stamped = set_cell_on_struct(&settings[0], "contact_id", Value::Int(1)).unwrap();
        assert_eq!(stamped.name, "theme");
        assert_eq!(stamped.contact_id, 1);
    }

    fn setting_schema() -> crate::schema::Schema {
        crate::schema::Schema::new(std::collections::HashMap::from([
            (
                "id".into(),
                crate::schema::SchemaColumn {
                    is_id: true,
                    ..crate::schema::SchemaColumn::new("integer")
                },
            ),
            ("contact_id".into(), crate::schema::SchemaColumn::new("integer")),
            ("name".into(), crate::schema::SchemaColumn::new("string")),
            ("value".into(), crate::schema::SchemaColumn::new("string")),
        ]))
    }

    fn pref_schema() -> crate::schema::Schema {
        crate::schema::Schema::new(std::collections::HashMap::from([
            ("name".into(), crate::schema::SchemaColumn::new("string")),
            ("locale".into(), crate::schema::SchemaColumn::new("string")),
            ("timezone".into(), crate::schema::SchemaColumn::new("string")),
        ]))
    }

    #[test]
    fn set_cell_keeps_dictionary_maps() {
        let house = House {
            settings: std::collections::HashMap::from([("theme".into(), "dark".into())]),
            prefs: std::collections::HashMap::from([(
                "home".into(),
                Pref {
                    locale: "en-GB".into(),
                    timezone: "Europe/London".into(),
                },
            )]),
            ..House::default()
        };
        let copied = set_cell_on_struct(&house, "id", Value::Int(9)).unwrap();
        assert_eq!(copied.settings.get("theme"), Some(&"dark".to_string()));
        assert_eq!(copied.prefs["home"].locale, "en-GB");
    }

    #[test]
    fn struct_payload_round_trips_object_map() {
        let house = House {
            prefs: std::collections::HashMap::from([(
                "home".into(),
                Pref {
                    locale: "en-GB".into(),
                    timezone: "Europe/London".into(),
                },
            )]),
            ..House::default()
        };
        let rows = payload_from_struct(&house, "prefs");
        assert_eq!(rows[0].get("key"), Some(&Value::from("home")));
        assert_eq!(rows[0].get("locale"), Some(&Value::from("en-GB")));
        assert_eq!(rows[0].get("value"), None);
        let copied = set_payload_on_struct(&House::default(), "prefs", rows).unwrap();
        assert_eq!(copied.prefs["home"].locale, "en-GB");
        assert_eq!(copied.prefs["home"].timezone, "Europe/London");
    }

    #[derive(Clone, Debug, PartialEq, Facet)]
    struct AddressStamp {
        id: i32,
        contact_id: String,
        line2: Option<String>,
        created: chrono::DateTime<chrono::Utc>,
        latitude: Option<i32>,
        address_type_name: String,
    }

    impl Default for AddressStamp {
        fn default() -> Self {
            Self {
                id: 0,
                contact_id: String::new(),
                line2: None,
                created: chrono::DateTime::<chrono::Utc>::default(),
                latitude: None,
                address_type_name: String::new(),
            }
        }
    }

    impl SchemaObject for AddressStamp {}

    #[test]
    fn stamp_contact_id_keeps_option_line2() {
        use crate::create_enrichment_strategy::set;

        let mut address = AddressStamp {
            line2: Some("Room 12".into()),
            address_type_name: "Home".into(),
            created: chrono::DateTime::parse_from_rfc3339("2024-06-01T12:00:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
            ..AddressStamp::default()
        };
        set(&mut address, "contact_id", Value::Int(9)).unwrap();
        assert_eq!(address.contact_id, "9");
        assert_eq!(address.line2.as_deref(), Some("Room 12"));
        assert_eq!(address.address_type_name, "Home");
        assert!(address.latitude.is_none());
    }

    #[tokio::test]
    async fn string_dictionary_without_related_property_reads_value_column() {
        use crate::default_readonly_enrichment_strategy::DefaultReadonlyEnrichmentStrategy;
        use crate::mocks::MockRepository;
        use crate::readonly_enrichment_strategy::ReadonlyEnrichmentStrategy;
        use std::sync::Arc;

        let mut repo = MockRepository::new();
        repo.schema = crate::schema::Schema::new(std::collections::HashMap::from([
            (
                "id".into(),
                crate::schema::SchemaColumn {
                    is_id: true,
                    ..crate::schema::SchemaColumn::new("integer")
                },
            ),
            ("parent_id".into(), crate::schema::SchemaColumn::new("integer")),
            ("name".into(), crate::schema::SchemaColumn::new("string")),
            ("note".into(), crate::schema::SchemaColumn::new("string")),
            ("value".into(), crate::schema::SchemaColumn::new("string")),
        ]));
        let mut row = Row::new();
        row.insert("parent_id".into(), Value::Int(1));
        row.insert("name".into(), Value::from("theme"));
        row.insert("note".into(), Value::from("side"));
        row.insert("value".into(), Value::from("dark"));
        repo.items.lock().expect("mock").push(row);
        let via = Arc::new(repo);
        let mut parents = vec![House {
            id: 1,
            ..House::default()
        }];
        DefaultReadonlyEnrichmentStrategy
            .apply(
                via,
                &crate::Enrichment::new(
                    "settings",
                    "id",
                    "parent_id",
                    Some("value".into()),
                    crate::EnrichmentPropertyType::Dictionary,
                )
                .with_dictionary_key("name"),
                &mut parents,
                None,
            )
            .await
            .unwrap();
        assert_eq!(parents[0].settings.get("theme").map(String::as_str), Some("dark"));
    }
}
