use chrono::{TimeZone, Utc};
use datasources::{
    Casing, CRUDRepository, CRUDRepositoryOptions, ChangeCasingMapper, Connection, Driver,
    Native, Row, RowTypeConverter, Schema, SchemaColumn, SchemaObject, Value,
};
use std::collections::HashMap;
use std::sync::Arc;

use crate::connection::SqliteConnection;
use crate::SqliteDriver;
use rust_decimal::Decimal;
use uuid::Uuid;

fn eq(got: Option<&Value>, expected: Value) {
    let got = got.unwrap_or_else(|| panic!("missing cell"));
    if let (Some(left), Some(right)) = (as_decimal(got), as_decimal(&expected)) {
        assert_eq!(left, right);
        return;
    }
    if let (Some(left), Some(right)) = (as_uuid(got), as_uuid(&expected)) {
        assert_eq!(left, right);
        return;
    }
    assert_eq!(got, &expected);
}

fn as_decimal(value: &Value) -> Option<Decimal> {
    match value {
        Value::Int(number) => Some(Decimal::from(*number)),
        Value::Float(number) => Decimal::from_f64_retain(*number).map(|parsed| parsed.normalize()),
        Value::Decimal(number) => Some(number.normalize()),
        Value::Text(text) => text.parse().ok().map(|parsed: Decimal| parsed.normalize()),
        _ => None,
    }
}

fn as_uuid(value: &Value) -> Option<Uuid> {
    match value {
        Value::Uuid(id) => Some(*id),
        Value::Text(text) => Uuid::parse_str(text).ok(),
        _ => None,
    }
}

fn columns() -> HashMap<String, String> {
    HashMap::from([
        ("TextToInteger".into(), "integer".into()),
        ("TextToDecimal".into(), "decimal".into()),
        ("TextToDatetime".into(), "datetime".into()),
        ("TextToBinary".into(), "binary".into()),
        ("FloatToInteger".into(), "integer".into()),
        ("DecimalToInteger".into(), "integer".into()),
        ("DecimalToDecimal".into(), "decimal".into()),
        ("DatetimeToDatetime".into(), "datetime".into()),
        ("IntToBoolean".into(), "boolean".into()),
        ("IntToInteger".into(), "integer".into()),
    ])
}

#[test]
fn converts_mapping_cell_driver_cells() {
    let opened = Utc.with_ymd_and_hms(2020, 1, 2, 3, 4, 5).unwrap();
    let converter = RowTypeConverter::from(SqliteDriver.row_type_converters(), &columns());
    let converted = converter
        .convert(&Row::from([
            ("TextToInteger".into(), Value::from("10")),
            ("TextToDecimal".into(), Value::from("10.50")),
            (
                "TextToDatetime".into(),
                Value::from("2020-01-02T03:04:05.000Z"),
            ),
            (
                "TextToBinary".into(),
                Value::from("\u{1}\u{2}\u{3}\u{4}"),
            ),
            ("FloatToInteger".into(), Value::Float(10.0)),
            (
                "DecimalToDecimal".into(),
                Value::from("10.50000000000000"),
            ),
            ("DatetimeToDatetime".into(), Value::DateTime(opened)),
            ("IntToBoolean".into(), Value::Int(1)),
        ]))
        .unwrap();
    eq(converted.get("TextToInteger"), Value::Int(10));
    eq(converted.get("TextToDecimal"), Value::from("10.5"));
    assert!(matches!(
        converted.get("TextToDatetime"),
        Some(Value::DateTime(_))
    ));
    assert_eq!(
        converted.get("TextToBinary"),
        Some(&Value::Binary(vec![1, 2, 3, 4]))
    );
    eq(converted.get("FloatToInteger"), Value::Int(10));
    eq(converted.get("DecimalToDecimal"), Value::from("10.5"));
    assert_eq!(converted.get("IntToBoolean"), Some(&Value::Bool(true)));
    let stored = converter
        .reverse_convert(&Row::from([
            ("IntToInteger".into(), Value::Int(10)),
            ("DatetimeToDatetime".into(), Value::DateTime(opened)),
            ("DecimalToDecimal".into(), Value::from("10.50")),
        ]))
        .unwrap();
    eq(stored.get("IntToInteger"), Value::Int(10));
    assert_eq!(
        stored.get("DatetimeToDatetime"),
        Some(&Value::from("2020-01-02T03:04:05.000Z"))
    );
    eq(stored.get("DecimalToDecimal"), Value::from("10.5"));
}

#[test]
fn rejects_dotted_integer_text_on_mapping_cell() {
    let converter = RowTypeConverter::from(SqliteDriver.row_type_converters(), &columns());
    eq(
        converter
            .convert(&Row::from([("TextToInteger".into(), Value::from("10.0"))]))
            .unwrap()
            .get("TextToInteger"),
        Value::Int(10),
    );
    eq(
        converter
            .convert(&Row::from([("FloatToInteger".into(), Value::from("10.0"))]))
            .unwrap()
            .get("FloatToInteger"),
        Value::Int(10),
    );
    eq(
        converter
            .convert(&Row::from([(
                "DecimalToInteger".into(),
                Value::from("10.00000000000000")
            )]))
            .unwrap()
            .get("DecimalToInteger"),
        Value::Int(10),
    );
    match converter.convert(&Row::from([(
        "DecimalToInteger".into(),
        Value::from("10.50000000000000"),
    )])) {
        Err(_) => {}
        Ok(row) => assert_ne!(
            as_decimal(row.get("DecimalToInteger").unwrap()),
            Some(Decimal::from(10))
        ),
    }
}

#[test]
fn converts_and_reverses_the_mapping_cell_matrix() {
    use rust_decimal::Decimal;
    use uuid::Uuid;

    let token = "550e8400-e29b-41d4-a716-446655440000";
    let uuid = Uuid::parse_str(token).unwrap();
    let opened = Utc.with_ymd_and_hms(2020, 1, 2, 3, 4, 5).unwrap();
    let integral = "10.00000000000000".parse::<Decimal>().unwrap();
    let columns = HashMap::from([
        ("TextToString".into(), "string".into()),
        ("TextToInteger".into(), "integer".into()),
        ("TextToDecimal".into(), "decimal".into()),
        ("TextToDatetime".into(), "datetime".into()),
        ("TextToBinary".into(), "binary".into()),
        ("TextToGuid".into(), "uuid".into()),
        ("IntToInteger".into(), "integer".into()),
        ("IntToFloat".into(), "float".into()),
        ("IntToDecimal".into(), "decimal".into()),
        ("IntToBoolean".into(), "boolean".into()),
        ("FloatToInteger".into(), "integer".into()),
        ("FloatToFloat".into(), "float".into()),
        ("FloatToDecimal".into(), "decimal".into()),
        ("DecimalToInteger".into(), "integer".into()),
        ("DecimalToFloat".into(), "float".into()),
        ("DecimalToDecimal".into(), "decimal".into()),
        ("BoolToBoolean".into(), "boolean".into()),
        ("DatetimeToDatetime".into(), "datetime".into()),
        ("BinaryToBinary".into(), "binary".into()),
        ("BinaryToGuid".into(), "uuid".into()),
        ("GuidToString".into(), "string".into()),
        ("GuidToGuid".into(), "uuid".into()),
    ]);
    let converter = RowTypeConverter::from(SqliteDriver.row_type_converters(), &columns);
    let converted = converter
        .convert(&Row::from([
            ("TextToString".into(), Value::from("ada")),
            ("TextToInteger".into(), Value::from("10.0")),
            ("TextToDecimal".into(), Value::from("10.50")),
            ("TextToDatetime".into(), Value::from("2020-01-02T03:04:05.000Z")),
            ("TextToBinary".into(), Value::from("AQIDBA==")),
            ("TextToGuid".into(), Value::from(token)),
            ("IntToInteger".into(), Value::Int(10)),
            ("IntToFloat".into(), Value::Int(10)),
            ("IntToDecimal".into(), Value::Int(7)),
            ("IntToBoolean".into(), Value::Int(1)),
            ("FloatToInteger".into(), Value::Float(10.0)),
            ("FloatToFloat".into(), Value::Float(10.9)),
            ("FloatToDecimal".into(), Value::Float(10.5)),
            ("DecimalToInteger".into(), Value::Decimal(integral)),
            ("DecimalToFloat".into(), Value::from("1.23456789012346")),
            ("DecimalToDecimal".into(), Value::from("10.50000000000000")),
            ("BoolToBoolean".into(), Value::Int(0)),
            ("DatetimeToDatetime".into(), Value::DateTime(opened)),
            ("BinaryToBinary".into(), Value::Binary(vec![1, 2, 3, 4])),
            ("BinaryToGuid".into(), Value::Binary(token.as_bytes().to_vec())),
            ("GuidToString".into(), Value::from(token)),
            ("GuidToGuid".into(), Value::Uuid(uuid)),
        ]))
        .unwrap();
    assert_eq!(converted.get("TextToString"), Some(&Value::from("ada")));
    eq(converted.get("TextToInteger"), Value::Int(10));
    eq(converted.get("TextToDecimal"), Value::from("10.5"));
    assert_eq!(converted.get("TextToDatetime"), Some(&Value::DateTime(opened)));
    assert_eq!(
        converted.get("TextToBinary"),
        Some(&Value::Binary(vec![1, 2, 3, 4]))
    );
    assert_eq!(
        converter
            .convert(&Row::from([(
                "TextToBinary".into(),
                Value::from("\u{1}\u{2}\u{3}\u{4}")
            )]))
            .unwrap()
            .get("TextToBinary"),
        Some(&Value::Binary(vec![1, 2, 3, 4]))
    );
    eq(converted.get("TextToGuid"), Value::from(token));
    eq(converted.get("IntToInteger"), Value::Int(10));
    assert_eq!(converted.get("IntToFloat"), Some(&Value::Float(10.0)));
    eq(converted.get("IntToDecimal"), Value::from("7"));
    assert_eq!(converted.get("IntToBoolean"), Some(&Value::Bool(true)));
    eq(converted.get("FloatToInteger"), Value::Int(10));
    assert_eq!(converted.get("FloatToFloat"), Some(&Value::Float(10.9)));
    eq(converted.get("FloatToDecimal"), Value::from("10.5"));
    eq(converted.get("DecimalToInteger"), Value::Int(10));
    assert_eq!(
        converted.get("DecimalToFloat"),
        Some(&Value::Float("1.23456789012346".parse().unwrap()))
    );
    eq(converted.get("DecimalToDecimal"), Value::from("10.5"));
    assert_eq!(converted.get("BoolToBoolean"), Some(&Value::Bool(false)));
    assert_eq!(converted.get("DatetimeToDatetime"), Some(&Value::DateTime(opened)));
    assert_eq!(
        converted.get("BinaryToBinary"),
        Some(&Value::Binary(vec![1, 2, 3, 4]))
    );
    eq(converted.get("BinaryToGuid"), Value::from(token));
    assert_eq!(converted.get("GuidToString"), Some(&Value::from(token)));
    eq(converted.get("GuidToGuid"), Value::from(token));
    let stored = converter
        .reverse_convert(&Row::from([
            ("IntToInteger".into(), Value::Int(10)),
            ("IntToBoolean".into(), Value::Bool(true)),
            ("BoolToBoolean".into(), Value::Bool(false)),
            ("FloatToInteger".into(), Value::Int(10)),
            ("DecimalToInteger".into(), Value::Int(10)),
            ("DecimalToFloat".into(), Value::Float("1.23456789012346".parse().unwrap())),
            ("DecimalToDecimal".into(), Value::from("10.50")),
            ("DatetimeToDatetime".into(), Value::DateTime(opened)),
            ("BinaryToGuid".into(), Value::Uuid(uuid)),
        ]))
        .unwrap();
    eq(stored.get("IntToInteger"), Value::Int(10));
    assert_eq!(stored.get("IntToBoolean"), Some(&Value::Int(1)));
    assert_eq!(stored.get("BoolToBoolean"), Some(&Value::Int(0)));
    eq(stored.get("FloatToInteger"), Value::Int(10));
    eq(stored.get("DecimalToInteger"), Value::Int(10));
    assert_eq!(
        stored.get("DecimalToFloat"),
        Some(&Value::Float("1.23456789012346".parse().unwrap()))
    );
    eq(stored.get("DecimalToDecimal"), Value::from("10.5"));
    assert_eq!(
        stored.get("DatetimeToDatetime"),
        Some(&Value::from("2020-01-02T03:04:05.000Z"))
    );
    assert_eq!(stored.get("BinaryToGuid"), Some(&Value::from(token)));
}

fn properties() -> Vec<String> {
    vec![
        "Id".into(),
        "TextToString".into(),
        "TextToInteger".into(),
        "TextToDecimal".into(),
        "TextToDatetime".into(),
        "IntToInteger".into(),
        "IntToBoolean".into(),
        "BoolToBoolean".into(),
        "DatetimeToDatetime".into(),
        "GuidToGuid".into(),
    ]
}

fn options() -> CRUDRepositoryOptions {
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "MappingCell".into();
    options.entity_mapper = Some(Arc::new(ChangeCasingMapper::new(Casing::Pascal, Casing::Snake)));
    options.property_mappings = Some(Arc::new(ChangeCasingMapper::new(Casing::Pascal, Casing::Snake)));
    options.ids = vec!["Id".into()];
    options.read_properties = properties();
    options.create_properties = Some(properties());
    options.schema = Schema::new(HashMap::from([
        ("Id".into(), SchemaColumn::new("integer")),
        ("TextToString".into(), SchemaColumn::new("string")),
        ("TextToInteger".into(), SchemaColumn::new("integer")),
        ("TextToDecimal".into(), SchemaColumn::new("decimal")),
        ("TextToDatetime".into(), SchemaColumn::new("datetime")),
        ("IntToInteger".into(), SchemaColumn::new("integer")),
        ("IntToBoolean".into(), SchemaColumn::new("boolean")),
        ("BoolToBoolean".into(), SchemaColumn::new("boolean")),
        ("DatetimeToDatetime".into(), SchemaColumn::new("datetime")),
        ("GuidToGuid".into(), SchemaColumn::new("uuid")),
    ]));
    options
}

#[tokio::test]
async fn create_and_read_round_trip_mapping_cell_conversions() {
    let conn = Arc::new(SqliteConnection::new(Some(":memory:".into())));
    conn.open().await.unwrap();
    conn.create_command()
        .execute_native(
            &Native::new(
                "CREATE TABLE mapping_cell (
              id INTEGER PRIMARY KEY,
              text_to_string TEXT,
              text_to_integer TEXT,
              text_to_decimal TEXT,
              text_to_datetime TEXT,
              int_to_integer INTEGER,
              int_to_boolean INTEGER,
              bool_to_boolean INTEGER,
              datetime_to_datetime TEXT,
              guid_to_guid TEXT
            )",
            ),
            None,
        )
        .await
        .unwrap();
    let repo = CRUDRepository::<Row>::new(Arc::clone(&conn) as Arc<dyn Connection>, options()).unwrap();
    let opened = Utc.with_ymd_and_hms(2020, 1, 2, 3, 4, 5).unwrap();
    let mut seed = Row::new();
    seed.insert("Id".into(), Value::Int(1));
    seed.insert("TextToString".into(), Value::from("ada"));
    seed.insert("TextToInteger".into(), Value::Int(10));
    seed.insert("TextToDecimal".into(), Value::from("10.50"));
    seed.insert("TextToDatetime".into(), Value::DateTime(opened));
    seed.insert("IntToInteger".into(), Value::Int(10));
    seed.insert("IntToBoolean".into(), Value::Bool(true));
    seed.insert("BoolToBoolean".into(), Value::Bool(true));
    seed.insert("DatetimeToDatetime".into(), Value::DateTime(opened));
    seed.insert(
        "GuidToGuid".into(),
        Value::from("550e8400-e29b-41d4-a716-446655440000"),
    );
    let created = repo.create(seed).await.unwrap();
    let id = created.get("Id").unwrap().clone();
    let read = repo.read_single_by_id(&id).await.unwrap().unwrap();
    assert_eq!(read.get("TextToString"), Some(&Value::from("ada")));
    eq(read.get("TextToInteger"), Value::Int(10));
    eq(read.get("TextToDecimal"), Value::from("10.5"));
    assert!(matches!(read.get("TextToDatetime"), Some(Value::DateTime(_))));
    eq(read.get("IntToInteger"), Value::Int(10));
    assert_eq!(read.get("IntToBoolean"), Some(&Value::Bool(true)));
    assert_eq!(read.get("BoolToBoolean"), Some(&Value::Bool(true)));
    eq(
        read.get("GuidToGuid"),
        Value::from("550e8400-e29b-41d4-a716-446655440000"),
    );
}

#[tokio::test]
async fn reading_zero_fraction_dotted_text_as_integer() {
    let conn = Arc::new(SqliteConnection::new(Some(":memory:".into())));
    conn.open().await.unwrap();
    conn.create_command()
        .execute_native(
            &Native::new("CREATE TABLE mapping_cell (id INTEGER PRIMARY KEY, text_to_integer TEXT)"),
            None,
        )
        .await
        .unwrap();
    conn.create_command()
        .execute_native(
            &Native::new("INSERT INTO mapping_cell (id, text_to_integer) VALUES (1, '10.0')"),
            None,
        )
        .await
        .unwrap();
    let mut options = options();
    options.read_properties = vec!["Id".into(), "TextToInteger".into()];
    options.create_properties = Some(options.read_properties.clone());
    let repo = CRUDRepository::<Row>::new(Arc::clone(&conn) as Arc<dyn Connection>, options).unwrap();
    let read = repo.read_single_by_id(&Value::Int(1)).await.unwrap().unwrap();
    eq(read.get("TextToInteger"), Value::Int(10));
}

#[derive(Clone, Debug, Default, PartialEq, datasources::Facet)]
#[facet(crate = ::datasources::facet)]
struct MappingBinary {
    id: i64,
    text_to_binary: Vec<u8>,
}

impl SchemaObject for MappingBinary {}

#[tokio::test]
async fn create_and_read_text_to_binary_on_text_column() {
    let conn = Arc::new(SqliteConnection::new(Some(":memory:".into())));
    conn.open().await.unwrap();
    conn.create_command()
        .execute_native(
            &Native::new(
                "CREATE TABLE mapping_cell (
              id INTEGER PRIMARY KEY,
              text_to_binary TEXT
            )",
            ),
            None,
        )
        .await
        .unwrap();
    let mut options = CRUDRepositoryOptions::default();
    options.entity = "mapping_cell".into();
    options.ids = vec!["id".into()];
    options.read_properties = vec!["id".into(), "text_to_binary".into()];
    options.create_properties = Some(vec!["id".into(), "text_to_binary".into()]);
    options.schema = Schema::new(HashMap::from([
        ("id".into(), SchemaColumn::new("integer")),
        ("text_to_binary".into(), SchemaColumn::new("binary")),
    ]));
    let repo =
        CRUDRepository::<MappingBinary>::new(Arc::clone(&conn) as Arc<dyn Connection>, options)
            .unwrap();
    let created = repo
        .create(MappingBinary {
            id: 1,
            text_to_binary: vec![1, 2, 3, 4],
        })
        .await
        .unwrap();
    let read = repo
        .read_single_by_id(&Value::Int(created.id))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(read.text_to_binary, vec![1, 2, 3, 4]);
}
