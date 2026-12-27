#![allow(unused_imports, unused_variables, dead_code)]
use datasources::uuid::Uuid;
use datasources::{Aggregate, DeleteStatement, ExecuteStoredProcedureStatement, ICRUDRepository, Operator, OrderBy, Parameter, Response, Result, SelectStatement, SelectStatementOptions, UpdateStatement, Value, Where, CRUDWriteOptions, DatasourceError, eq};
use futures_util::TryStreamExt;
use std::sync::Arc;
use super::super::Role;
use super::super::RoleCreate;

pub struct RolesService {
    repository: Arc<dyn ICRUDRepository<Role>>,
}

impl RolesService {
    pub fn new(repository: Arc<dyn ICRUDRepository<Role>>) -> Self {
        Self { repository }
    }
    pub async fn create(&self, input: RoleCreate) -> Result<Role> {
        let mut item = Role::default();
        item.name = input.name.clone();
        item.description = input.description.clone();
        item.is_enabled = input.is_enabled.clone();
        self.repository.create(item).await
    }
    pub async fn get_by_name(&self, name: String) -> Result<Vec<Role>> {
        let clause = Where::new(Operator::equals("name", Value::from(name.clone())));
        let fields = ["id".to_string(), "uuid".to_string(), "created".to_string(), "updated".to_string(), "version".to_string(), "name".to_string(), "description".to_string(), "is_enabled".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "Role",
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
    pub async fn get_single_by_uuid(&self, uuid: uuid::Uuid) -> Result<Option<Role>> {
        let clause = Where::new(Operator::equals("uuid", Value::from(uuid.clone())));
        let fields = ["id".to_string(), "uuid".to_string(), "created".to_string(), "updated".to_string(), "version".to_string(), "name".to_string(), "description".to_string(), "is_enabled".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "Role",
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
    pub async fn get_by_is_enabled(&self, is_enabled: bool) -> Result<Vec<Role>> {
        let clause = Where::new(Operator::equals("is_enabled", Value::from(is_enabled.clone())));
        let fields = ["id".to_string(), "uuid".to_string(), "created".to_string(), "updated".to_string(), "version".to_string(), "name".to_string(), "description".to_string(), "is_enabled".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "Role",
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
    pub async fn get_by_greater_than_id(&self, id: i64) -> Result<Vec<Role>> {
        let clause = Where::new(Operator::greater_than("id", Value::from(id.clone())));
        let fields = ["id".to_string(), "uuid".to_string(), "created".to_string(), "updated".to_string(), "version".to_string(), "name".to_string(), "description".to_string(), "is_enabled".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "Role",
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
    pub async fn get_name_by_id(&self, id: i64) -> Result<Vec<String>> {
        let clause = Where::new(Operator::equals("id", Value::from(id.clone())));
        let fields = ["name".to_string()];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "Role",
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
        Ok(rows.into_iter().map(|row| row.name).collect())
    }
    pub async fn get_count_by_greater_than_id(&self, id: i64) -> Result<i32> {
        let clause = Where::new(Operator::greater_than("id", Value::from(id.clone())));
        let fields = [Aggregate::count("*")];
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let query = SelectStatement::new(SelectStatementOptions {
            table: "Role",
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
    pub async fn update_by(&self, item: Role) -> Result<Response> {
        let expected = item.version.clone();
        let clause = Where::binary("id", eq, Value::from(item.id.clone())).and("version", eq, Value::from(expected.clone()));
        let response = self.repository.update(item.clone(), Some(&clause), Some(&CRUDWriteOptions { require_one_row: true })).await?;
        if response.rows_affected != 1 {
            return Err(DatasourceError::message(format!("Update affected {} rows", response.rows_affected)));
        }
        Ok(response)
    }
    pub async fn delete_by_name(&self, name: String) -> Result<Response> {
        let clause = Where::new(Operator::equals("name", Value::from(name.clone())));
        let _statement = DeleteStatement::new("Role", Some(&clause));
        let item = Role::default();
        self.repository.delete(item.clone(), Some(&clause), None).await
    }
}
