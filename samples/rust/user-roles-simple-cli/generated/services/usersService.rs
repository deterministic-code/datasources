#![allow(unused_imports, unused_variables, dead_code)]
use datasources::uuid::Uuid;
use datasources::{Aggregate, DeleteStatement, ExecuteStoredProcedureStatement, ICRUDRepository, Operator, OrderBy, Parameter, Response, Result, SelectStatement, SelectStatementOptions, UpdateStatement, Value, Where};
use futures_util::TryStreamExt;
use std::sync::Arc;
use super::super::UserBase;
use super::super::UserBaseCreate;

pub struct UsersService {
    repository: Arc<dyn ICRUDRepository<UserBase>>,
}

impl UsersService {
    pub fn new(repository: Arc<dyn ICRUDRepository<UserBase>>) -> Self {
        Self { repository }
    }
    pub async fn create(&self, input: UserBaseCreate) -> Result<UserBase> {
        let mut item = UserBase::default();
        item.username = input.username.clone();
        item.password = input.password.clone();
        item.is_enabled = input.is_enabled.clone();
        self.repository.create(item).await
    }
    pub async fn get_by_username(&self, username: String) -> Result<Vec<UserBase>> {
        let clause = Where::new(Operator::equals("username", Value::from(username.clone())));
        let fields = ["id".to_string(), "uuid".to_string(), "created".to_string(), "updated".to_string(), "username".to_string(), "password".to_string(), "is_enabled".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "UserBase",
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
    pub async fn get_single_by_uuid(&self, uuid: Uuid) -> Result<Option<UserBase>> {
        let clause = Where::new(Operator::equals("uuid", Value::from(uuid.clone())));
        let fields = ["id".to_string(), "uuid".to_string(), "created".to_string(), "updated".to_string(), "username".to_string(), "password".to_string(), "is_enabled".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "UserBase",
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
        self.repository.read_single(Some(&query), None).await
    }
    pub async fn get_by_is_enabled(&self, is_enabled: bool) -> Result<Vec<UserBase>> {
        let clause = Where::new(Operator::equals("is_enabled", Value::from(is_enabled.clone())));
        let fields = ["id".to_string(), "uuid".to_string(), "created".to_string(), "updated".to_string(), "username".to_string(), "password".to_string(), "is_enabled".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "UserBase",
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
    pub async fn get_by_greater_than_id(&self, id: i32) -> Result<Vec<UserBase>> {
        let clause = Where::new(Operator::greater_than("id", Value::from(id.clone())));
        let fields = ["id".to_string(), "uuid".to_string(), "created".to_string(), "updated".to_string(), "username".to_string(), "password".to_string(), "is_enabled".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "UserBase",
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
    pub async fn get_username_by_id(&self, id: i32) -> Result<Vec<String>> {
        let clause = Where::new(Operator::equals("id", Value::from(id.clone())));
        let fields = ["username".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "UserBase",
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
        Ok(rows.into_iter().map(|row| row.username).collect())
    }
    pub async fn get_count_by_greater_than_id(&self, id: i32) -> Result<i32> {
        let clause = Where::new(Operator::greater_than("id", Value::from(id.clone())));
        let fields = [Aggregate::count("*")];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "UserBase",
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
    pub async fn update_by(&self, item: UserBase) -> Result<Response> {
        self.repository.update(item.clone(), None, None).await
    }
    pub async fn delete_by_username(&self, username: String) -> Result<Response> {
        let clause = Where::new(Operator::equals("username", Value::from(username.clone())));
        let _statement = DeleteStatement::new("UserBase", Some(&clause));
        let item = UserBase::default();
        self.repository.delete(item.clone(), Some(&clause), None).await
    }
}
