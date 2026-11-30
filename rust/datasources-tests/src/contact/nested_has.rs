use datasources::{decode_rows, Row, Value};

pub fn nested_has(row: &Row, into: &str, field: &str, want: &str) -> bool {
    decode_rows(row.get(into)).iter().any(|child| cell_has(child, field, want))
}

fn cell_has(row: &Row, field: &str, want: &str) -> bool {
    row.iter().any(|(key, value)| {
        if key.eq_ignore_ascii_case(field) && value.wire_text() == want {
            return true;
        }
        decode_rows(Some(value))
            .iter()
            .any(|nested| cell_has(nested, field, want))
    })
}

pub fn nested_cell(row: &Row, into: &str, field: &str) -> Option<Value> {
    decode_rows(row.get(into))
        .into_iter()
        .next()
        .and_then(|child| {
            child
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(field))
                .map(|(_, value)| value.clone())
        })
}
