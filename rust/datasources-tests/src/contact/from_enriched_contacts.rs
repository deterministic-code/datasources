use super::contact_view::{AddressView, ContactView, PhoneView};
use datasources::{decode_rows, Row, Value};

fn text(row: &Row, key: &str) -> String {
    match row.get(key) {
        None | Some(Value::Null) => String::new(),
        Some(value) => value.wire_text(),
    }
}

fn id_of(row: &Row, key: &str) -> i64 {
    match row.get(key) {
        Some(Value::Int(number)) => *number,
        Some(other) => other.wire_text().parse().unwrap_or(0),
        None => 0,
    }
}

fn nested_text(row: &Row, key: &str, field: &str) -> String {
    decode_rows(row.get(key))
        .into_iter()
        .next()
        .map(|child| text(&child, field))
        .unwrap_or_default()
}

pub fn from_enriched_contacts(rows: &[Row]) -> Vec<ContactView> {
    rows.iter()
        .map(|row| ContactView {
            id: id_of(row, "Id"),
            first_name: text(row, "FirstName"),
            last_name: text(row, "LastName"),
            email: text(row, "Email"),
            contact_source_name: nested_text(row, "ContactSource", "Name"),
            contact_type_name: nested_text(row, "ContactType", "Name"),
            addresses: decode_rows(row.get("Addresses"))
                .into_iter()
                .map(|child| AddressView {
                    id: id_of(&child, "Id"),
                    line1: text(&child, "Line1"),
                    city: text(&child, "City"),
                    address_type_name: nested_text(&child, "AddressType", "Name"),
                })
                .collect(),
            phones: decode_rows(row.get("Phones"))
                .into_iter()
                .map(|child| PhoneView {
                    id: id_of(&child, "Id"),
                    number: text(&child, "Number"),
                    phone_type_name: nested_text(&child, "PhoneType", "Name"),
                })
                .collect(),
        })
        .collect()
}
