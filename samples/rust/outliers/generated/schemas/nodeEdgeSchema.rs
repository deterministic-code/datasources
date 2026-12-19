use datasources::{Schema, SchemaColumn};
use std::collections::HashMap;

pub fn node_edge_schema() -> Schema {
    Schema::new(HashMap::from([
        ("from_node_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: false }),
        ("to_node_id".into(), SchemaColumn { type_name: "integer".into(), nullable: false, has_default: false, is_id: false }),
    ]))
}
