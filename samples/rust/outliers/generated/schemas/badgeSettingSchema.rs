use datasources::{Schema, SchemaColumn};
use std::collections::HashMap;

pub fn badge_setting_schema() -> Schema {
    Schema::new(HashMap::from([
        ("id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: true }),
        ("parent_badge_id".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: false, is_id: false }),
        ("parent_code".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ("name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ("value".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
    ]))
}
