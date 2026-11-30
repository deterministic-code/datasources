use crate::command::SqliteCommand;
use crate::connection::SqliteConnection;
use datasources::{
    Casing, ChangeCasingMapper, Command, Connection, CRUDRepository, CRUDRepositoryOptions, Entity,
    Enrichment, EnrichmentPropertyType, Native, Row, Schema, SchemaColumn, Value,
};
use futures_util::TryStreamExt;
use std::sync::Arc;

fn record(pairs: &[(&str, Value)]) -> Row {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), value.clone()))
        .collect()
}

fn num(row: &Row, key: &str) -> i64 {
    match row.get(key) {
        Some(Value::Int(id)) => *id,
        _ => panic!("{key}"),
    }
}

fn text(row: &Row, key: &str) -> String {
    match row.get(key) {
        Some(Value::Text(value)) => value.clone(),
        _ => panic!("{key}"),
    }
}

fn mapped_crud(connection: Arc<dyn Connection>, entity: &str, schema: Schema) -> CRUDRepository {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = entity.into();
    options.ids = vec!["Id".into()];
    options.property_mappings = Some(Arc::new(ChangeCasingMapper::new(Casing::Pascal, Casing::Snake)));
    options.schema = schema;
    CRUDRepository::<Row>::new(connection, options).unwrap()
}

fn schema(columns: &[(&str, SchemaColumn)]) -> Schema {
    Schema::new(
        columns
            .iter()
            .map(|(name, column)| ((*name).to_string(), column.clone()))
            .collect(),
    )
}

fn id_column() -> SchemaColumn {
    SchemaColumn {
        type_name: "integer".into(),
        is_id: true,
        ..SchemaColumn::new("integer")
    }
}

async fn open() -> (
    Arc<dyn Connection>,
    CRUDRepository,
    CRUDRepository,
    Arc<CRUDRepository>,
    Arc<CRUDRepository>,
) {
    let connection = Arc::new(SqliteConnection::new(Some(":memory:".into())));
    connection.open().await.unwrap();
    let command = SqliteCommand::new(Arc::clone(&connection));
    for sql in [
        "CREATE TABLE plays (id INTEGER PRIMARY KEY AUTOINCREMENT, finished TEXT)",
        "CREATE TABLE play_users (id INTEGER PRIMARY KEY AUTOINCREMENT, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL)",
        "CREATE TABLE play_user_settings (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL, name TEXT NOT NULL, value TEXT NOT NULL)",
        "CREATE TABLE play_user_events (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT, created TEXT, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL, name TEXT NOT NULL)",
    ] {
        command.execute_native(&Native::new(sql), None).await.unwrap();
    }
    let boxed: Arc<dyn Connection> = connection;
    let integer = SchemaColumn::new("integer");
    let string = SchemaColumn::new("string");
    let uuid = SchemaColumn::new("uuid");
    let datetime = SchemaColumn::new("datetime");
    let plays = mapped_crud(
        Arc::clone(&boxed),
        "plays",
        schema(&[("Id", id_column()), ("Finished", SchemaColumn { nullable: true, ..string.clone() })]),
    );
    let users = mapped_crud(
        Arc::clone(&boxed),
        "play_users",
        schema(&[("Id", id_column()), ("PlayId", integer.clone()), ("UserId", integer.clone())]),
    );
    let settings = Arc::new(mapped_crud(
        Arc::clone(&boxed),
        "play_user_settings",
        schema(&[
            ("Id", id_column()),
            ("Uuid", uuid.clone()),
            ("PlayId", integer.clone()),
            ("UserId", integer.clone()),
            ("Name", string.clone()),
            ("Value", string.clone()),
        ]),
    ));
    let events = Arc::new(mapped_crud(
        Arc::clone(&boxed),
        "play_user_events",
        schema(&[
            ("Id", id_column()),
            ("Uuid", uuid),
            ("Created", datetime),
            ("PlayId", integer.clone()),
            ("UserId", integer),
            ("Name", string),
        ]),
    ));
    (boxed, plays, users, settings, events)
}

fn nest(
    plays: &mut CRUDRepository,
    mut users: CRUDRepository,
    settings: Arc<CRUDRepository>,
    events: Arc<CRUDRepository>,
) {
    users
        .add_enriched(
            Enrichment::new(
                "Settings",
                "PlayId",
                "PlayId",
                Some("Value".into()),
                EnrichmentPropertyType::Dictionary,
            )
            .with_dictionary_key("Name")
            .with_keys(&[("PlayId", "PlayId"), ("UserId", "UserId")]),
            settings,
            None,
        )
        .add_enriched(
            Enrichment::new("Events", "PlayId", "PlayId", None, EnrichmentPropertyType::List)
                .with_keys(&[("PlayId", "PlayId"), ("UserId", "UserId")]),
            events.clone(),
            None,
        );
    plays
        .add_enriched(
            Enrichment::new("Users", "Id", "PlayId", None, EnrichmentPropertyType::List),
            Arc::new(users),
            None,
        )
        .add_enriched(
            Enrichment::new("UserEvents", "Id", "PlayId", None, EnrichmentPropertyType::List),
            events,
            None,
        );
}

async fn seed(
    plays: &CRUDRepository,
    users: &CRUDRepository,
    settings: &CRUDRepository,
    events: &CRUDRepository,
) -> (Value, Vec<i64>, Vec<String>, Vec<i64>, Vec<String>) {
    let play = plays.create(record(&[("Finished", Value::from("open"))])).await.unwrap();
    let play_id = play.get("Id").unwrap().clone();
    let mut setting_ids = Vec::new();
    let mut setting_uuids = Vec::new();
    let mut event_ids = Vec::new();
    let mut event_uuids = Vec::new();
    for user_id in [11_i64, 12] {
        users
            .create(record(&[
                ("PlayId", play_id.clone()),
                ("UserId", Value::from(user_id)),
            ]))
            .await
            .unwrap();
        for (name, value) in [("theme", "dark"), ("lives", "3")] {
            let row = settings
                .create(record(&[
                    ("PlayId", play_id.clone()),
                    ("UserId", Value::from(user_id)),
                    ("Name", Value::from(name)),
                    ("Value", Value::from(value)),
                    ("Uuid", Value::from(format!("set-{user_id}-{name}"))),
                ]))
                .await
                .unwrap();
            setting_ids.push(num(&row, "Id"));
            setting_uuids.push(text(&row, "Uuid"));
        }
        let row = events
            .create(record(&[
                ("PlayId", play_id.clone()),
                ("UserId", Value::from(user_id)),
                ("Name", Value::from("join")),
                ("Uuid", Value::from(format!("evt-{user_id}"))),
                ("Created", Value::from("2020-01-01T00:00:00Z")),
            ]))
            .await
            .unwrap();
        event_ids.push(num(&row, "Id"));
        event_uuids.push(text(&row, "Uuid"));
    }
    (play_id, setting_ids, setting_uuids, event_ids, event_uuids)
}

#[tokio::test]
async fn parent_column_update_keeps_nested_dictionary_and_list_ids() {
    let (_connection, mut plays, users, settings, events) = open().await;
    let (play_id, setting_ids, setting_uuids, event_ids, event_uuids) =
        seed(&plays, &users, &settings, &events).await;
    nest(&mut plays, users, settings.clone(), events.clone());
    let mut play = plays.read_single_by_id(&play_id).await.unwrap().unwrap();
    play.insert("Finished".into(), Value::from("2026-01-01T00:00:00Z"));
    plays.update(play, None).await.unwrap();
    let stored_settings = settings.read(None, None).try_collect::<Vec<_>>().await.unwrap();
    let stored_events = events.read(None, None).try_collect::<Vec<_>>().await.unwrap();
    assert_eq!(stored_settings.len(), 4);
    assert_eq!(stored_events.len(), 2);
    let mut ids: Vec<i64> = stored_settings.iter().map(|row| num(row, "Id")).collect();
    ids.sort();
    let mut expected = setting_ids;
    expected.sort();
    assert_eq!(ids, expected);
    let mut uuids: Vec<String> = stored_settings.iter().map(|row| text(row, "Uuid")).collect();
    uuids.sort();
    let mut expected_uuids = setting_uuids;
    expected_uuids.sort();
    assert_eq!(uuids, expected_uuids);
    let mut eids: Vec<i64> = stored_events.iter().map(|row| num(row, "Id")).collect();
    eids.sort();
    let mut expected_events = event_ids;
    expected_events.sort();
    assert_eq!(eids, expected_events);
    let mut euuids: Vec<String> = stored_events.iter().map(|row| text(row, "Uuid")).collect();
    euuids.sort();
    let mut expected_event_uuids = event_uuids;
    expected_event_uuids.sort();
    assert_eq!(euuids, expected_event_uuids);
}

#[tokio::test]
async fn dictionary_update_deletes_removed_keys_and_inserts_new_keys() {
    let (_connection, mut plays, users, settings, events) = open().await;
    let (play_id, _, _, _, _) = seed(&plays, &users, &settings, &events).await;
    nest(&mut plays, users, settings.clone(), events);
    let mut play = plays.read_single_by_id(&play_id).await.unwrap().unwrap();
    play.insert("Finished".into(), Value::from("2026-01-01T00:00:00Z"));
    let mut users_rows = play.payload("Users");
    let theme = settings
        .read(None, None)
        .try_collect::<Vec<_>>()
        .await
        .unwrap()
        .into_iter()
        .find(|row| text(row, "Name") == "theme" && num(row, "UserId") == 11)
        .unwrap();
    let theme_id = num(&theme, "Id");
    let first = users_rows
        .iter_mut()
        .find(|row| num(row, "UserId") == 11)
        .unwrap();
    first.set_payload(
        "Settings",
        vec![
            record(&[("Name", Value::from("theme")), ("Value", Value::from("light"))]),
            record(&[("Name", Value::from("locale")), ("Value", Value::from("en"))]),
        ],
    ).unwrap();
    play.set_payload("Users", users_rows).unwrap();
    plays.update(play, None).await.unwrap();
    let stored = settings.read(None, None).try_collect::<Vec<_>>().await.unwrap();
    let user_eleven: Vec<_> = stored.iter().filter(|row| num(row, "UserId") == 11).collect();
    assert_eq!(user_eleven.len(), 2);
    let kept = user_eleven.iter().find(|row| text(row, "Name") == "theme").unwrap();
    assert_eq!(num(kept, "Id"), theme_id);
    assert_eq!(text(kept, "Value"), "light");
    assert!(user_eleven.iter().any(|row| text(row, "Name") == "locale"));
    assert!(!user_eleven.iter().any(|row| text(row, "Name") == "lives"));
}

#[tokio::test]
async fn list_update_deletes_an_event_dropped_from_both_lists() {
    let (_connection, mut plays, users, settings, events) = open().await;
    let (play_id, _, _, event_ids, _) = seed(&plays, &users, &settings, &events).await;
    nest(&mut plays, users, settings, events.clone());
    let mut play = plays.read_single_by_id(&play_id).await.unwrap().unwrap();
    play.insert("Finished".into(), Value::from("2026-01-01T00:00:00Z"));
    let keep_id = event_ids[1];
    let drop_id = event_ids[0];
    let kept_events: Vec<Row> = play
        .payload("UserEvents")
        .into_iter()
        .filter(|row| num(row, "Id") != drop_id)
        .collect();
    play.set_payload("UserEvents", kept_events).unwrap();
    let mut users_rows = play.payload("Users");
    for user in &mut users_rows {
        let nested: Vec<Row> = user
            .payload("Events")
            .into_iter()
            .filter(|row| num(row, "Id") != drop_id)
            .collect();
        user.set_payload("Events", nested).unwrap();
    }
    play.set_payload("Users", users_rows).unwrap();
    plays.update(play, None).await.unwrap();
    let stored = events.read(None, None).try_collect::<Vec<_>>().await.unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(num(&stored[0], "Id"), keep_id);
}
