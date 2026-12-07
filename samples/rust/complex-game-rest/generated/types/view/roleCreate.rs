// schema-version: 1.0
#[allow(unused_imports)]
use super::*;
/// View RoleCreate.
#[derive(Clone, Debug, PartialEq, datasources::Facet)]
#[facet(crate = ::datasources::facet)]
pub struct RoleCreate {
    pub name: String,
    pub description: String,
    pub is_enabled: bool,
}
impl Default for RoleCreate {
    fn default() -> Self {
        Self {
            name: String::new(),
            description: String::new(),
            is_enabled: true,
        }
    }
}
