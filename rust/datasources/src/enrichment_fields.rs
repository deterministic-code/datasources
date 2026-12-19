use crate::converters::{assigned, SchemaObject};
use crate::default_write_enrichment_strategy::{decode_rows, encode_rows};
use crate::result::Result;
use crate::row::Row;
use crate::value::Value;
use facet::Peek;

pub fn payload_from_row(row: &Row, name: &str) -> Vec<Row> {
    decode_rows(row.get(name))
}

pub fn set_payload_on_row(row: &mut Row, name: &str, rows: Vec<Row>) {
    row.insert(name.to_string(), encode_rows(&rows));
}

pub fn payload_from_struct<T: SchemaObject>(item: &T, name: &str) -> Vec<Row> {
    SchemaObject::nested_payload(item, name)
}

pub fn cell_from_row(row: &Row, name: &str) -> Option<Value> {
    row.get(name).cloned()
}

pub fn set_cell_on_row(row: &mut Row, name: &str, value: Value) {
    row.insert(name.to_string(), value);
}

pub fn cell_from_struct<T: SchemaObject>(item: &T, name: &str) -> Option<Value> {
    item.reverse_to_row().remove(name)
}

pub fn set_cell_on_struct<T: SchemaObject>(item: &T, name: &str, cell: Value) -> Result<T> {
    let mut next = item.clone();
    let mut row = next.reverse_to_row();
    row.insert(name.to_string(), cell);
    next.assign_from_row(&row, &assigned)?;
    Ok(next)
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
    set_payload_on_struct(
        item,
        name,
        items.iter().map(|item| item.row_with_payloads()).collect(),
    )
}

pub fn set_one_on_struct<T: SchemaObject, R: SchemaObject>(item: &T, name: &str, related: R) -> Result<T> {
    set_payload_on_struct(item, name, vec![related.row_with_payloads()])
}

pub fn set_payload_on_struct<T: SchemaObject>(item: &T, name: &str, rows: Vec<Row>) -> Result<T> {
    let mut next = item.clone();
    next.apply_nested(name, rows)?;
    Ok(next)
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

    impl SchemaObject for Kid {
        fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> Result<()> {
            self.id = crate::assign_i64(from, "id", cells)?;
            self.label = crate::assign_string(from, "label", cells)?;
            self.extra = crate::assign_string_opt(from, "extra", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("id".into(), Value::from(self.id));
            row.insert("label".into(), Value::from(self.label.clone()));
            row.insert("extra".into(), Value::from(self.extra.clone()));
            row
        }
    }

    impl SchemaObject for Pref {
        fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> Result<()> {
            self.locale = crate::assign_string(from, "locale", cells)?;
            self.timezone = crate::assign_string(from, "timezone", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("locale".into(), Value::from(self.locale.clone()));
            row.insert("timezone".into(), Value::from(self.timezone.clone()));
            row
        }
    }

    impl SchemaObject for House {
        fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> Result<()> {
            self.id = crate::assign_i64(from, "id", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("id".into(), Value::from(self.id));
            row
        }

        fn nested_payload(&self, name: &str) -> Vec<Row> {
            match name {
                "kids" => self.kids.iter().map(|item| item.row_with_payloads()).collect(),
                "settings" => self
                    .settings
                    .iter()
                    .map(|(key, value)| {
                        let mut row = Row::new();
                        row.insert("key".into(), Value::from(key.clone()));
                        row.insert("value".into(), Value::from(value.clone()));
                        row
                    })
                    .collect(),
                "prefs" => self
                    .prefs
                    .iter()
                    .map(|(key, value)| {
                        let mut row = value.row_with_payloads();
                        row.insert("key".into(), Value::from(key.clone()));
                        row
                    })
                    .collect(),
                _ => Vec::new(),
            }
        }

        fn apply_nested(&mut self, name: &str, rows: Vec<Row>) -> Result<()> {
            match name {
                "kids" => {
                    let mut items = Vec::with_capacity(rows.len());
                    for row in rows {
                        let mut item = Kid::default();
                        item.assign_from_row(&row, &assigned)?;
                        item.hydrate_payloads(&row)?;
                        items.push(item);
                    }
                    self.kids = items;
                    Ok(())
                }
                "settings" => {
                    self.settings = rows
                        .into_iter()
                        .filter_map(|row| {
                            let key = row.get("key").or_else(|| row.get("Key"))?.wire_text();
                            let value = row
                                .get("value")
                                .or_else(|| row.get("Value"))
                                .map(Value::wire_text)
                                .unwrap_or_default();
                            Some((key, value))
                        })
                        .collect();
                    Ok(())
                }
                "prefs" => {
                    let mut items = std::collections::HashMap::new();
                    for row in rows {
                        let key = row
                            .get("key")
                            .or_else(|| row.get("Key"))
                            .map(Value::wire_text)
                            .unwrap_or_default();
                        let mut item = Pref::default();
                        item.assign_from_row(&row, &assigned)?;
                        item.hydrate_payloads(&row)?;
                        items.insert(key, item);
                    }
                    self.prefs = items;
                    Ok(())
                }
                _ => Ok(()),
            }
        }

        fn hydrate_payloads(&mut self, row: &Row) -> Result<()> {
            for name in ["kids", "settings", "prefs"] {
                if let Some(cell) = row.get(name) {
                    self.apply_nested(name, decode_rows(Some(cell)))?;
                }
            }
            Ok(())
        }

        fn merge_payloads(&self, row: &mut Row) {
            for name in ["kids", "settings", "prefs"] {
                let nested = SchemaObject::nested_payload(self, name);
                if !nested.is_empty() {
                    row.insert(name.into(), encode_rows(&nested));
                }
            }
        }
    }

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

    impl SchemaObject for Tagged {
        fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> Result<()> {
            self.uuid = crate::assign_uuid(from, "uuid", cells)?;
            self.label = crate::assign_string(from, "label", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("uuid".into(), Value::from(self.uuid));
            row.insert("label".into(), Value::from(self.label.clone()));
            row
        }
    }

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct Album {
        tags: Vec<Tagged>,
    }

    impl SchemaObject for Album {
        fn nested_payload(&self, name: &str) -> Vec<Row> {
            match name {
                "tags" => self.tags.iter().map(|item| item.row_with_payloads()).collect(),
                _ => Vec::new(),
            }
        }

        fn apply_nested(&mut self, name: &str, rows: Vec<Row>) -> Result<()> {
            match name {
                "tags" => {
                    let mut items = Vec::with_capacity(rows.len());
                    for row in rows {
                        let mut item = Tagged::default();
                        item.assign_from_row(&row, &assigned)?;
                        items.push(item);
                    }
                    self.tags = items;
                    Ok(())
                }
                _ => Ok(()),
            }
        }

        fn hydrate_payloads(&mut self, row: &Row) -> Result<()> {
            if let Some(cell) = row.get("tags") {
                self.apply_nested("tags", decode_rows(Some(cell)))?;
            }
            Ok(())
        }
    }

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

    impl SchemaObject for PlayUserRow {
        fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> Result<()> {
            self.id = crate::assign_i64(from, "id", cells)?;
            self.user_id = crate::assign_i64(from, "user_id", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("id".into(), Value::from(self.id));
            row.insert("user_id".into(), Value::from(self.user_id));
            row
        }

        fn nested_payload(&self, name: &str) -> Vec<Row> {
            match name {
                "events" => self.events.iter().map(|item| item.row_with_payloads()).collect(),
                "settings" => self
                    .settings
                    .iter()
                    .map(|(key, value)| {
                        let mut row = Row::new();
                        row.insert("key".into(), Value::from(key.clone()));
                        row.insert("value".into(), Value::from(value.clone()));
                        row
                    })
                    .collect(),
                _ => Vec::new(),
            }
        }

        fn apply_nested(&mut self, name: &str, rows: Vec<Row>) -> Result<()> {
            match name {
                "events" => {
                    let mut items = Vec::with_capacity(rows.len());
                    for row in rows {
                        let mut item = Kid::default();
                        item.assign_from_row(&row, &assigned)?;
                        items.push(item);
                    }
                    self.events = items;
                    Ok(())
                }
                "settings" => {
                    self.settings = rows
                        .into_iter()
                        .filter_map(|row| {
                            let key = row.get("key").or_else(|| row.get("Key"))?.wire_text();
                            let value = row
                                .get("value")
                                .or_else(|| row.get("Value"))
                                .map(Value::wire_text)
                                .unwrap_or_default();
                            Some((key, value))
                        })
                        .collect();
                    Ok(())
                }
                _ => Ok(()),
            }
        }

        fn hydrate_payloads(&mut self, row: &Row) -> Result<()> {
            for name in ["events", "settings"] {
                if let Some(cell) = row.get(name) {
                    self.apply_nested(name, decode_rows(Some(cell)))?;
                }
            }
            Ok(())
        }

        fn merge_payloads(&self, row: &mut Row) {
            for name in ["events", "settings"] {
                let nested = SchemaObject::nested_payload(self, name);
                if !nested.is_empty() {
                    row.insert(name.into(), encode_rows(&nested));
                }
            }
        }
    }

    impl SchemaObject for PlayRow {
        fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> Result<()> {
            self.id = crate::assign_i64(from, "id", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("id".into(), Value::from(self.id));
            row
        }

        fn nested_payload(&self, name: &str) -> Vec<Row> {
            match name {
                "users" => self.users.iter().map(|item| item.row_with_payloads()).collect(),
                "user_events" => self.user_events.iter().map(|item| item.row_with_payloads()).collect(),
                _ => Vec::new(),
            }
        }

        fn apply_nested(&mut self, name: &str, rows: Vec<Row>) -> Result<()> {
            match name {
                "users" => {
                    let mut items = Vec::with_capacity(rows.len());
                    for row in rows {
                        let mut item = PlayUserRow::default();
                        item.assign_from_row(&row, &assigned)?;
                        item.hydrate_payloads(&row)?;
                        items.push(item);
                    }
                    self.users = items;
                    Ok(())
                }
                "user_events" => {
                    let mut items = Vec::with_capacity(rows.len());
                    for row in rows {
                        let mut item = Kid::default();
                        item.assign_from_row(&row, &assigned)?;
                        items.push(item);
                    }
                    self.user_events = items;
                    Ok(())
                }
                _ => Ok(()),
            }
        }
    }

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

    impl SchemaObject for Nested {
        fn nested_payload(&self, name: &str) -> Vec<Row> {
            match name {
                "parent" => self
                    .parent
                    .as_ref()
                    .map(|item| vec![item.row_with_payloads()])
                    .unwrap_or_default(),
                _ => Vec::new(),
            }
        }

        fn apply_nested(&mut self, name: &str, rows: Vec<Row>) -> Result<()> {
            match name {
                "parent" => {
                    self.parent = match rows.into_iter().next() {
                        Some(row) => {
                            let mut item = Kid::default();
                            item.assign_from_row(&row, &assigned)?;
                            Some(Box::new(item))
                        }
                        None => None,
                    };
                    Ok(())
                }
                _ => Ok(()),
            }
        }
    }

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

    impl SchemaObject for Play {
        fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> Result<()> {
            self.id = crate::assign_i64(from, "id", cells)?;
            self.finished = crate::assign_datetime_opt(from, "finished", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("id".into(), Value::from(self.id));
            row.insert("finished".into(), Value::from(self.finished));
            row
        }

        fn nested_payload(&self, name: &str) -> Vec<Row> {
            match name {
                "states" => self.states.iter().map(|item| item.row_with_payloads()).collect(),
                _ => Vec::new(),
            }
        }

        fn apply_nested(&mut self, name: &str, rows: Vec<Row>) -> Result<()> {
            match name {
                "states" => {
                    let mut items = Vec::with_capacity(rows.len());
                    for row in rows {
                        let mut item = Kid::default();
                        item.assign_from_row(&row, &assigned)?;
                        items.push(item);
                    }
                    self.states = items;
                    Ok(())
                }
                _ => Ok(()),
            }
        }
    }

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

    impl SchemaObject for Versioned {
        fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> Result<()> {
            self.id = crate::assign_i64(from, "id", cells)?;
            self.version = crate::assign_binary(from, "version", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("id".into(), Value::from(self.id));
            row.insert("version".into(), Value::from(self.version.clone()));
            row
        }

        fn nested_payload(&self, name: &str) -> Vec<Row> {
            match name {
                "kids" => self.kids.iter().map(|item| item.row_with_payloads()).collect(),
                _ => Vec::new(),
            }
        }

        fn apply_nested(&mut self, name: &str, rows: Vec<Row>) -> Result<()> {
            match name {
                "kids" => {
                    let mut items = Vec::with_capacity(rows.len());
                    for row in rows {
                        let mut item = Kid::default();
                        item.assign_from_row(&row, &assigned)?;
                        items.push(item);
                    }
                    self.kids = items;
                    Ok(())
                }
                _ => Ok(()),
            }
        }

        fn hydrate_payloads(&mut self, row: &Row) -> Result<()> {
            if let Some(cell) = row.get("kids") {
                self.apply_nested("kids", decode_rows(Some(cell)))?;
            }
            Ok(())
        }
    }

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

    impl SchemaObject for SettingRow {
        fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> Result<()> {
            self.id = crate::assign_i32(from, "id", cells)?;
            self.uuid = crate::assign_string(from, "uuid", cells)?;
            self.created = crate::assign_datetime(from, "created", cells)?;
            self.updated = crate::assign_datetime(from, "updated", cells)?;
            self.version = crate::assign_binary(from, "version", cells)?;
            self.contact_id = crate::assign_i32(from, "contact_id", cells)?;
            self.name = crate::assign_string(from, "name", cells)?;
            self.value = crate::assign_string(from, "value", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("id".into(), Value::from(self.id));
            row.insert("uuid".into(), Value::from(self.uuid.clone()));
            row.insert("created".into(), Value::from(self.created));
            row.insert("updated".into(), Value::from(self.updated));
            row.insert("version".into(), Value::from(self.version.clone()));
            row.insert("contact_id".into(), Value::from(self.contact_id));
            row.insert("name".into(), Value::from(self.name.clone()));
            row.insert("value".into(), Value::from(self.value.clone()));
            row
        }
    }

    #[derive(Clone, Debug, Default, PartialEq, Facet)]
    struct PrefRow {
        id: i32,
        name: String,
        locale: String,
        timezone: String,
    }

    impl SchemaObject for PrefRow {
        fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> Result<()> {
            self.id = crate::assign_i32(from, "id", cells)?;
            self.name = crate::assign_string(from, "name", cells)?;
            self.locale = crate::assign_string(from, "locale", cells)?;
            self.timezone = crate::assign_string(from, "timezone", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("id".into(), Value::from(self.id));
            row.insert("name".into(), Value::from(self.name.clone()));
            row.insert("locale".into(), Value::from(self.locale.clone()));
            row.insert("timezone".into(), Value::from(self.timezone.clone()));
            row
        }
    }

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

    impl SchemaObject for AddressStamp {
        fn assign_from_row(&mut self, from: &Row, cells: crate::AssignCells<'_>) -> Result<()> {
            self.id = crate::assign_i32(from, "id", cells)?;
            self.contact_id = crate::assign_string(from, "contact_id", cells)?;
            self.line2 = crate::assign_string_opt(from, "line2", cells)?;
            self.created = crate::assign_datetime(from, "created", cells)?;
            self.latitude = crate::assign_i32_opt(from, "latitude", cells)?;
            self.address_type_name = crate::assign_string(from, "address_type_name", cells)?;
            Ok(())
        }

        fn reverse_to_row(&self) -> Row {
            let mut row = Row::new();
            row.insert("id".into(), Value::from(self.id));
            row.insert("contact_id".into(), Value::from(self.contact_id.clone()));
            row.insert("line2".into(), Value::from(self.line2.clone()));
            row.insert("created".into(), Value::from(self.created));
            row.insert("latitude".into(), Value::from(self.latitude));
            row.insert("address_type_name".into(), Value::from(self.address_type_name.clone()));
            row
        }
    }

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
        assert_eq!(address.contact_id, "");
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
