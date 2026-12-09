use super::command::MysqlCommand;
use super::connection::MysqlConnection;
use super::isolate;
use datasources::{Command, Connection, Native, Value};
use std::sync::Arc;
use std::time::Instant;

async fn exec(connection: &Arc<MysqlConnection>, sql: &str) {
    MysqlCommand::new(connection.clone())
        .execute_native(&Native::new(sql), None)
        .await
        .unwrap();
}

async fn count(connection: &Arc<MysqlConnection>, sql: &str) -> i64 {
    let reader = MysqlCommand::new(connection.clone())
        .execute_reader_native(&Native::new(sql), None)
        .await
        .unwrap();
    assert!(reader.next().await.unwrap());
    match reader.current().unwrap().get("n").expect("n") {
        Value::Int(value) => *value,
        other => panic!("expected int, got {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn pooled_reads_overlap() {
    let isolated = isolate::create().await;
    let conn = Arc::new(MysqlConnection::new(Some(isolated.url.clone())));
    conn.open().await.unwrap();
    let started = Instant::now();
    let sleep = |connection: Arc<MysqlConnection>| async move {
        MysqlCommand::new(connection)
            .execute_native(&Native::new("SELECT SLEEP(1)"), None)
            .await
    };
    tokio::try_join!(sleep(conn.clone()), sleep(conn.clone())).unwrap();
    assert!(
        started.elapsed().as_millis() < 1500,
        "reads serialized on one connection: {:?}",
        started.elapsed()
    );
    conn.close().await.ok();
    isolated.drop().await;
}

#[tokio::test]
async fn transaction_is_not_visible_on_another_connection() {
    let isolated = isolate::create().await;
    let writer = Arc::new(MysqlConnection::new(Some(isolated.url.clone())));
    let reader = Arc::new(MysqlConnection::new(Some(isolated.url.clone())));
    writer.open().await.unwrap();
    reader.open().await.unwrap();
    exec(
        &writer,
        "CREATE TABLE t (id INTEGER PRIMARY KEY AUTO_INCREMENT, name TEXT)",
    )
    .await;
    let txn = writer.start_transaction(None).await.unwrap();
    exec(&writer, "INSERT INTO t (name) VALUES ('hidden')").await;
    assert_eq!(count(&writer, "SELECT COUNT(*) AS n FROM t").await, 1);
    assert_eq!(count(&reader, "SELECT COUNT(*) AS n FROM t").await, 0);
    txn.commit().await.unwrap();
    assert_eq!(count(&reader, "SELECT COUNT(*) AS n FROM t").await, 1);
    writer.close().await.ok();
    reader.close().await.ok();
    isolated.drop().await;
}

#[tokio::test]
async fn committed_row_is_visible_on_the_pool() {
    let isolated = isolate::create().await;
    let conn = Arc::new(MysqlConnection::new(Some(isolated.url.clone())));
    conn.open().await.unwrap();
    exec(
        &conn,
        "CREATE TABLE t (id INTEGER PRIMARY KEY AUTO_INCREMENT, name TEXT)",
    )
    .await;
    exec(&conn, "INSERT INTO t (name) VALUES ('ada')").await;
    assert_eq!(count(&conn, "SELECT COUNT(*) AS n FROM t").await, 1);
    conn.close().await.ok();
    isolated.drop().await;
}
