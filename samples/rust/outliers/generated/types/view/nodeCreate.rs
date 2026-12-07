// schema-version: 1.0
#[allow(unused_imports)]
use super::*;
/// View NodeCreate.
#[derive(Clone, Debug, PartialEq, Default, datasources::Facet)]
#[facet(crate = ::datasources::facet)]
pub struct NodeCreate {
    pub value: String,
}
