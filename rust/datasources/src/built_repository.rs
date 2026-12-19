use crate::connection::Connection;
use crate::converters::{RowTypeConverter, TypeConverter};
use crate::mappers::Mapper;
use crate::readonly_repository_statements::ReadonlyRepositoryStatements;
use crate::row::Row;
use crate::schema::Schema;
use std::sync::Arc;

pub struct BuiltRepository<T = Row> {
    pub connection: Arc<dyn Connection>,
    pub row_converter: Option<RowTypeConverter>,
    pub object_converter: Box<dyn TypeConverter<T, Row> + Send + Sync>,
    pub property_mappings: Arc<dyn Mapper<String, String> + Send + Sync>,
    pub entity_mapper: Arc<dyn Mapper<String, String> + Send + Sync>,
    pub statements: ReadonlyRepositoryStatements,
    pub schema: Schema,
    pub ids: Vec<String>,
}
