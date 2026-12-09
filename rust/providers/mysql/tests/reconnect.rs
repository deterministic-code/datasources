use super::command::MysqlCommand;
use super::connection::MysqlConnection;
use super::isolate;
use datasources::{Command, Connection, Native, Value};
use std::sync::Arc;

fn connection_id(value: &Value) -> u64 {
    match value {
        Value::Int(id) => *id as u64,
        Value::Text(text) => text.parse().expect("connection id"),
        other => panic!("expected connection id, got {other:?}"),
    }
}

async fn session_id(command: &MysqlCommand) -> u64 {
    let reader = command
        .execute_reader_native(&Native::new("SELECT CONNECTION_ID() AS id"), None)
        .await
        .unwrap();
    assert!(reader.next().await.unwrap());
    connection_id(reader.current().unwrap().get("id").expect("id"))
}

async fn kill(url: &str, id: u64) {
    let killer = Arc::new(MysqlConnection::new(Some(url.to_string())));
    killer.open().await.unwrap();
    MysqlCommand::new(killer.clone())
        .execute_native(&Native::new(format!("KILL CONNECTION {id}")), None)
        .await
        .unwrap();
    killer.close().await.ok();
}

#[tokio::test]
async fn reconnects_after_kill() {
    let isolated = isolate::create().await;
    let conn = Arc::new(MysqlConnection::new(Some(isolated.url.clone())));
    conn.open().await.unwrap();
    let command = MysqlCommand::new(conn.clone());
    let id = session_id(&command).await;
    kill(&isolated.url, id).await;
    let reader = command
        .execute_reader_native(&Native::new("SELECT 1 AS n"), None)
        .await
        .unwrap();
    assert!(reader.next().await.unwrap());
    assert_eq!(reader.current().unwrap().get("n"), Some(&Value::Int(1)));
    conn.close().await.ok();
    isolated.drop().await;
}

#[tokio::test]
async fn does_not_retry_inside_transaction() {
    let isolated = isolate::create().await;
    let conn = Arc::new(MysqlConnection::new(Some(isolated.url.clone())));
    conn.open().await.unwrap();
    let command = MysqlCommand::new(conn.clone());
    let id = session_id(&command).await;
    conn.start_transaction(None).await.unwrap();
    kill(&isolated.url, id).await;
    let error = command
        .execute_native(&Native::new("SELECT 1"), None)
        .await
        .expect_err("killed transaction");
    assert!(!error.to_string().is_empty());
    conn.close().await.ok();
    isolated.drop().await;
}
