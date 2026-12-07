// schema-version: 1.0
#[allow(unused_imports)]
use super::*;
/// View UserBaseCreate.
#[derive(Clone, Debug, PartialEq, datasources::Facet)]
#[facet(crate = ::datasources::facet)]
pub struct UserBaseCreate {
    pub username: String,
    pub password: String,
    pub is_enabled: bool,
}
impl Default for UserBaseCreate {
    fn default() -> Self {
        Self {
            username: String::new(),
            password: String::new(),
            is_enabled: true,
        }
    }
}
