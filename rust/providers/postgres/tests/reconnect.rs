use super::command::PostgresCommand;
use super::connection::PostgresConnection;
use super::isolate;
use datasources::{Command, Connection, Native, Value};
use std::sync::Arc;

fn pid(value: &Value) -> i32 {
    match value {
        Value::Int(id) => *id as i32,
        Value::Text(text) => text.parse().expect("pid"),
        other => panic!("expected pid, got {other:?}"),
    }
}

async fn backend_pid(command: &PostgresCommand) -> i32 {
    let reader = command
        .execute_reader_native(&Native::new("SELECT pg_backend_pid() AS id"), None)
        .await
        .unwrap();
    assert!(reader.next().await.unwrap());
    pid(reader.current().unwrap().get("id").expect("id"))
}

async fn terminate(url: &str, id: i32) {
    let killer = Arc::new(PostgresConnection::new(Some(url.to_string()), None));
    killer.open().await.unwrap();
    PostgresCommand::new(killer.clone())
        .execute_native(
            &Native::new(format!("SELECT pg_terminate_backend({id})")),
            None,
        )
        .await
        .unwrap();
    killer.close().await.ok();
}

#[tokio::test]
async fn reconnects_after_terminate() {
    let Some(isolated) = isolate::create().await else {
        return;
    };
    let conn = Arc::new(PostgresConnection::new(Some(isolated.url.clone()), None));
    conn.open().await.unwrap();
    let command = PostgresCommand::new(conn.clone());
    let id = backend_pid(&command).await;
    terminate(&isolated.url, id).await;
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
    let Some(isolated) = isolate::create().await else {
        return;
    };
    let conn = Arc::new(PostgresConnection::new(Some(isolated.url.clone()), None));
    conn.open().await.unwrap();
    let command = PostgresCommand::new(conn.clone());
    conn.start_transaction(None).await.unwrap();
    let id = backend_pid(&command).await;
    terminate(&isolated.url, id).await;
    let error = command
        .execute_native(&Native::new("SELECT 1"), None)
        .await
        .expect_err("terminated transaction");
    assert!(!error.to_string().is_empty());
    conn.close().await.ok();
    isolated.drop().await;
}
