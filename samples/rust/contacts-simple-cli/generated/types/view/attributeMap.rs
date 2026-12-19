// schema-version: 1.0
#[allow(unused_imports)]
use super::*;
/// View AttributeMap.
#[derive(Clone, Debug, PartialEq, Default, datasources::Facet)]
#[facet(crate = ::datasources::facet)]
pub struct AttributeMap {
    pub key: String,
    pub value: String,
}
