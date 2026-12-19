#![allow(unused_imports, unused_variables, dead_code)]
use datasources::uuid::Uuid;
use datasources::{Aggregate, DeleteStatement, ExecuteStoredProcedureStatement, ICRUDRepository, Operator, OrderBy, Parameter, Response, Result, SelectStatement, SelectStatementOptions, UpdateStatement, Value, Where};
use futures_util::TryStreamExt;
use std::sync::Arc;
use super::super::Node;
use super::super::NodeCreate;

pub struct NodesService {
    repository: Arc<dyn ICRUDRepository<Node>>,
}

impl NodesService {
    pub fn new(repository: Arc<dyn ICRUDRepository<Node>>) -> Self {
        Self { repository }
    }
    pub async fn create(&self, input: NodeCreate) -> Result<Node> {
        let mut item = Node::default();
        item.value = input.value.clone();
        self.repository.create(item).await
    }
    pub async fn get_by_value(&self, value: String) -> Result<Vec<Node>> {
        let clause = Where::new(Operator::equals("value", Value::from(value.clone())));
        let fields = ["id".to_string(), "value".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "Node",
            fields: &field_refs,
            aliases: &[],
            where_clause: Some(&clause),
            joins: &[],
            group_by: &[],
            having: None,
            order_by: &[],
            limit: None,
            distinct: false,
            offset: None,
        });
        self.repository.read(Some(&query), None).try_collect().await
    }
    pub async fn get_by_greater_than_id(&self, id: i32) -> Result<Vec<Node>> {
        let clause = Where::new(Operator::greater_than("id", Value::from(id.clone())));
        let fields = ["id".to_string(), "value".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "Node",
            fields: &field_refs,
            aliases: &[],
            where_clause: Some(&clause),
            joins: &[],
            group_by: &[],
            having: None,
            order_by: &[],
            limit: None,
            distinct: false,
            offset: None,
        });
        self.repository.read(Some(&query), None).try_collect().await
    }
    pub async fn get_value_by_id(&self, id: i32) -> Result<Vec<String>> {
        let clause = Where::new(Operator::equals("id", Value::from(id.clone())));
        let fields = ["value".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "Node",
            fields: &field_refs,
            aliases: &[],
            where_clause: Some(&clause),
            joins: &[],
            group_by: &[],
            having: None,
            order_by: &[],
            limit: None,
            distinct: false,
            offset: None,
        });
        let rows = self.repository.read(Some(&query), None).try_collect::<Vec<_>>().await?;
        Ok(rows.into_iter().map(|row| row.value).collect())
    }
    pub async fn get_count_by_greater_than_id(&self, id: i32) -> Result<i32> {
        let clause = Where::new(Operator::greater_than("id", Value::from(id.clone())));
        let fields = [Aggregate::count("*")];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "Node",
            fields: &field_refs,
            aliases: &[],
            where_clause: Some(&clause),
            joins: &[],
            group_by: &[],
            having: None,
            order_by: &[],
            limit: Some(1),
            distinct: false,
            offset: None,
        });
        let _ = self.repository.read(Some(&query), None);
        Ok(Default::default())
    }
    pub async fn update_by(&self, item: Node) -> Result<Response> {
        self.repository.update(item.clone(), None, None).await
    }
    pub async fn delete_by_value(&self, value: String) -> Result<Response> {
        let clause = Where::new(Operator::equals("value", Value::from(value.clone())));
        let _statement = DeleteStatement::new("Node", Some(&clause));
        let item = Node::default();
        self.repository.delete(item.clone(), Some(&clause), None).await
    }
}
