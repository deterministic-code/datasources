use crate::converters::{is_column, struct_fields, SchemaObject};
use crate::mappers::{DeterministicTypeMapper, Mapper};
use crate::schema::{Schema, SchemaColumn};
use facet::{Def, Type, UserType};
use std::collections::{HashMap, HashSet};

pub struct SchemaOf;

impl SchemaOf {
    pub fn from<T: SchemaObject>() -> Schema {
        let mut columns = HashMap::new();
        collect(T::SHAPE, &mut HashSet::new(), &mut columns);
        Schema {
            type_name: std::any::type_name::<T>()
                .rsplit("::")
                .next()
                .unwrap_or("")
                .to_string(),
            columns,
        }
    }
}

fn collect(
    shape: &'static facet::Shape,
    seen: &mut HashSet<usize>,
    columns: &mut HashMap<String, SchemaColumn>,
) {
    let id = shape as *const facet::Shape as usize;
    if !seen.insert(id) {
        return;
    }
    let Ok(fields) = struct_fields(shape) else {
        return;
    };
    let mapper = DeterministicTypeMapper::new();
    for field in fields {
        let inner = field.shape();
        if is_column(inner) {
            let mapped = mapper.map(kind(inner).into());
            if !mapped.is_empty() {
                columns
                    .entry(field.name.to_string())
                    .or_insert_with(|| SchemaColumn::new(mapped));
            }
            continue;
        }
        match inner.def {
            Def::List(list) if list.t.type_identifier != "u8" => collect(list.t, seen, columns),
            Def::Option(option) => collect(option.t(), seen, columns),
            _ if matches!(inner.ty, Type::User(UserType::Struct(_))) => collect(inner, seen, columns),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SchemaOf;
    use crate::converters::SchemaObject;
    use facet::Facet;

    #[derive(Clone, Default, Facet)]
    struct User {
        id: i64,
        username: String,
        is_enabled: bool,
    }

    impl SchemaObject for User {}

    #[derive(Clone, Default, Facet)]
    struct UserRole {
        user_id: uuid::Uuid,
        name: String,
    }

    impl SchemaObject for UserRole {}

    #[derive(Clone, Default, Facet)]
    struct UsersView {
        key: uuid::Uuid,
        roles: Vec<UserRole>,
    }

    impl SchemaObject for UsersView {}

    #[test]
    fn from_maps_facet_fields_to_canonical_types() {
        let schema = SchemaOf::from::<User>();
        assert_eq!(schema.type_name, "User");
        assert_eq!(schema.types().get("id").map(String::as_str), Some("biginteger"));
        assert_eq!(schema.types().get("username"), None);
        assert_eq!(schema.types().get("is_enabled").map(String::as_str), Some("boolean"));
    }

    #[test]
    fn from_includes_nested_list_columns() {
        let schema = SchemaOf::from::<UsersView>();
        assert_eq!(schema.types().get("key").map(String::as_str), Some("uuid"));
        assert_eq!(schema.types().get("user_id").map(String::as_str), Some("uuid"));
        assert_eq!(schema.types().get("name"), None);
        assert_eq!(schema.types().get("roles"), None);
    }
}

fn kind(shape: &'static facet::Shape) -> &'static str {
    match shape.def {
        Def::Option(option) => option.t().type_identifier,
        _ => shape.type_identifier,
    }
}
