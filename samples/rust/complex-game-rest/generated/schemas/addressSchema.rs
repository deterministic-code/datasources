use datasources::{Schema, SchemaColumn};
use std::collections::HashMap;

pub fn address_schema() -> Schema {
    Schema::new(HashMap::from([
        ("id".into(), SchemaColumn { type_name: "biginteger".into(), nullable: false, has_default: false, is_id: true }),
        ("uuid".into(), SchemaColumn { type_name: "uuid".into(), nullable: false, has_default: true, is_id: false }),
        ("created".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
        ("updated".into(), SchemaColumn { type_name: "datetime".into(), nullable: false, has_default: true, is_id: false }),
        ("version".into(), SchemaColumn { type_name: "binary".into(), nullable: false, has_default: true, is_id: false }),
        ("latitude".into(), SchemaColumn { type_name: "integer".into(), nullable: true, has_default: false, is_id: false }),
        ("label_note".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
        ("floor".into(), SchemaColumn { type_name: "unsignedinteger".into(), nullable: true, has_default: false, is_id: false }),
        ("score".into(), SchemaColumn { type_name: "decimal".into(), nullable: true, has_default: false, is_id: false }),
        ("external_id".into(), SchemaColumn { type_name: "uuid".into(), nullable: true, has_default: false, is_id: false }),
        ("is_verified".into(), SchemaColumn { type_name: "boolean".into(), nullable: true, has_default: false, is_id: false }),
        ("verified_at".into(), SchemaColumn { type_name: "datetime".into(), nullable: true, has_default: false, is_id: false }),
        ("stamp".into(), SchemaColumn { type_name: "binary".into(), nullable: true, has_default: false, is_id: false }),
        ("contact_id".into(), SchemaColumn { type_name: "biginteger".into(), nullable: false, has_default: false, is_id: false }),
        ("line1".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ("line2".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
        ("city".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ("region".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
        ("postal_code".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
        ("country".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
        ("address_type_name".into(), SchemaColumn { type_name: "string".into(), nullable: false, has_default: false, is_id: false }),
        ("description".into(), SchemaColumn { type_name: "string".into(), nullable: true, has_default: false, is_id: false }),
    ]))
}
