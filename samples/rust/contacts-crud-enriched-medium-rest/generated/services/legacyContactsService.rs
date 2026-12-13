#![allow(unused_imports, unused_variables, dead_code)]
use datasources::uuid::Uuid;
use datasources::{Aggregate, DeleteStatement, ExecuteStoredProcedureStatement, ICRUDRepository, Operator, OrderBy, Parameter, Response, Result, SelectStatement, SelectStatementOptions, UpdateStatement, Value, Where};
use futures_util::TryStreamExt;
use std::sync::Arc;
use super::super::LegacyContact;

pub struct LegacyContactsService {
    repository: Arc<dyn ICRUDRepository<LegacyContact>>,
}

impl LegacyContactsService {
    pub fn new(repository: Arc<dyn ICRUDRepository<LegacyContact>>) -> Self {
        Self { repository }
    }
    pub async fn get_by_email(&self, email: String) -> Result<Vec<LegacyContact>> {
        let clause = Where::new(Operator::equals("email", Value::from(email.clone())));
        let fields = ["key".to_string(), "first_name".to_string(), "last_name".to_string(), "email".to_string(), "imported_at".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "LegacyContact",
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
    pub async fn get_by_first_name_and_last_name(&self, first_name: String, last_name: String) -> Result<Vec<LegacyContact>> {
        let clause = Where::new(Operator::and(Operator::equals("first_name", Value::from(first_name.clone())), Operator::equals("last_name", Value::from(last_name.clone()))));
        let fields = ["key".to_string(), "first_name".to_string(), "last_name".to_string(), "email".to_string(), "imported_at".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "LegacyContact",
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
    pub async fn update_set_first_name_by_email(&self, first_name: String, email: String) -> Result<Response> {
        let clause = Where::new(Operator::equals("email", Value::from(email.clone())));
        let _statement = UpdateStatement::new("LegacyContact", &[Parameter::new("first_name", Value::from(first_name.clone()))], Some(&clause));
        let mut item = self.repository.read_single_where(&clause, None).await?.unwrap_or_default();
        item.first_name = first_name;
        self.repository.update(item.clone(), Some(&clause), None).await
    }
    pub async fn delete_by_email(&self, email: String) -> Result<Response> {
        let clause = Where::new(Operator::equals("email", Value::from(email.clone())));
        let _statement = DeleteStatement::new("LegacyContact", Some(&clause));
        let item = LegacyContact::default();
        self.repository.delete(item.clone(), Some(&clause), None).await
    }
}
