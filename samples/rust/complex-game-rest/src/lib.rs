mod datasources_providers;
pub use api::Api;
pub use datasources_providers::register;
pub use crate::generated::{
    AddressType, Category, Contact, ContactSource, Game, GameState, Group, Item, ItemLink, PhoneType, Review, Role,
    Skill, User,
};
pub use crate::generated::Repositories;

#[path = "generated.rs"]
pub(crate) mod generated;

pub mod api;
pub mod clock;
mod json_object;

#[cfg(test)]
mod api_tests;
