use crate::crud_write_options::CRUDWriteOptions;
use crate::entity::Entity;
use crate::value::Value;
use crate::repository::{ICRUDRepository, IReadonlyRepository};
use crate::response::Response;
use crate::result::Result;
use crate::row::Row;
use crate::schema::Schema;
use crate::IWhere;
use async_trait::async_trait;
use std::sync::Arc;

/// A child reader the shared row code can call without a record type.
#[doc(hidden)]
#[async_trait]
pub trait RowSource: Send + Sync {
    async fn read_where_rows(&self, clause: &dyn IWhere) -> Result<Vec<Row>>;
    async fn read_all_rows(&self) -> Result<Vec<Row>>;
    fn schema(&self) -> Schema;
}

pub(crate) struct ViaRows<T: Entity> {
    pub(crate) via: Arc<dyn IReadonlyRepository<T>>,
}

#[async_trait]
impl<T: Entity> RowSource for ViaRows<T> {
    async fn read_where_rows(&self, clause: &dyn IWhere) -> Result<Vec<Row>> {
        self.via.read_rows_where(clause).await
    }

    async fn read_all_rows(&self) -> Result<Vec<Row>> {
        self.via.read_all_rows().await
    }

    fn schema(&self) -> Schema {
        self.via.schema().clone()
    }
}

/// How a built-in child fill runs on rows. `Custom` stays on the struct.
#[doc(hidden)]
pub enum RowMatch {
    Custom,
    Level { batch: usize },
    HashSet { batch: usize },
    Tree,
    Graph { link: Arc<dyn RowSource> },
}

/// A child writer the shared row code can call without a record type.
#[async_trait]
pub(crate) trait RowWriter: Send + Sync {
    async fn create_row(&self, item: Row) -> Result<Row>;
    async fn update_row(
        &self,
        item: Row,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response>;
    async fn delete_row(
        &self,
        item: Row,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response>;
    async fn read_where_rows(&self, clause: &dyn IWhere) -> Result<Vec<Row>>;
    fn id_names(&self) -> Vec<String>;
    fn schema(&self) -> Schema;
    fn converted_properties(&self) -> Vec<String>;
}

pub(crate) struct ViaWrite<T: Entity> {
    pub(crate) via: Arc<dyn ICRUDRepository<T>>,
}

#[async_trait]
impl<T: Entity> RowWriter for ViaWrite<T> {
    async fn create_row(&self, item: Row) -> Result<Row> {
        self.via.create_row(item).await
    }

    async fn update_row(
        &self,
        item: Row,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response> {
        self.via.update_row(item, by_where, options).await
    }

    async fn delete_row(
        &self,
        item: Row,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response> {
        self.via.delete_row(item, by_where, options).await
    }

    async fn read_where_rows(&self, clause: &dyn IWhere) -> Result<Vec<Row>> {
        self.via.read_rows_where(clause).await
    }

    fn id_names(&self) -> Vec<String> {
        self.via.id_names()
    }

    fn schema(&self) -> Schema {
        self.via.schema().clone()
    }

    fn converted_properties(&self) -> Vec<String> {
        self.via.converted_properties()
    }
}

#[async_trait]
pub(crate) trait RowLookup: Send + Sync {
    async fn lookup(&self, property: &str, name: crate::value::Value, key: &str) -> Result<Option<crate::value::Value>>;
    async fn lookup_batch(
        &self,
        property: &str,
        names: &[crate::value::Value],
        key: &str,
    ) -> Result<std::collections::HashMap<String, crate::value::Value>>;
}

#[async_trait]
impl<T: Entity> RowLookup for ViaRows<T> {
    async fn lookup(&self, property: &str, name: Value, key: &str) -> Result<Option<Value>> {
        let found = self
            .via
            .read_single_where(&crate::Where::new(crate::Operator::equals(property, name)), None)
            .await?;
        Ok(found.and_then(|item| item.cell(key)))
    }

    async fn lookup_batch(
        &self,
        property: &str,
        names: &[Value],
        key: &str,
    ) -> Result<std::collections::HashMap<String, Value>> {
        crate::stored_enrichment::lookup_batch_via(&self.via, property, names, key).await
    }
}
