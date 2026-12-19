use datasources::{Schema, SchemaColumn};
use std::collections::HashMap;

pub fn badge_view_schema() -> Schema {
    Schema::new(HashMap::from([
        ("badge_id".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: false, is_id: true }),
        ("code".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: true }),
        ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
    ]))
}
