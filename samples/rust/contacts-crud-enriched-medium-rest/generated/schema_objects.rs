use datasources::SchemaObject;
use super::*;

impl SchemaObject for Address {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_datetime(from, "updated", cells)?;
        self.version = datasources::assign_binary(from, "version", cells)?;
        self.latitude = datasources::assign_i32_opt(from, "latitude", cells)?;
        self.label_note = datasources::assign_string_opt(from, "label_note", cells)?;
        self.floor = datasources::assign_u32_opt(from, "floor", cells)?;
        self.score = datasources::assign_decimal_opt(from, "score", cells)?;
        self.external_id = datasources::assign_uuid_opt(from, "external_id", cells)?;
        self.is_verified = datasources::assign_bool_opt(from, "is_verified", cells)?;
        self.verified_at = datasources::assign_datetime_opt(from, "verified_at", cells)?;
        self.stamp = datasources::assign_binary_opt(from, "stamp", cells)?;
        self.contact_id = datasources::assign_i32(from, "contact_id", cells)?;
        self.line1 = datasources::assign_string(from, "line1", cells)?;
        self.line2 = datasources::assign_string_opt(from, "line2", cells)?;
        self.city = datasources::assign_string(from, "city", cells)?;
        self.region = datasources::assign_string_opt(from, "region", cells)?;
        self.postal_code = datasources::assign_string_opt(from, "postal_code", cells)?;
        self.country = datasources::assign_string_opt(from, "country", cells)?;
        self.address_type_name = datasources::assign_string(from, "address_type_name", cells)?;
        self.description = datasources::assign_string_opt(from, "description", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("latitude".to_string(), datasources::Value::from(self.latitude.clone()));
        row.insert("label_note".to_string(), datasources::Value::from(self.label_note.clone()));
        row.insert("floor".to_string(), datasources::Value::from(self.floor.clone()));
        row.insert("score".to_string(), datasources::Value::from(self.score.clone()));
        row.insert("external_id".to_string(), datasources::Value::from(self.external_id.clone()));
        row.insert("is_verified".to_string(), datasources::Value::from(self.is_verified.clone()));
        row.insert("verified_at".to_string(), datasources::Value::from(self.verified_at.clone()));
        row.insert("stamp".to_string(), datasources::Value::from(self.stamp.clone()));
        row.insert("contact_id".to_string(), datasources::Value::from(self.contact_id.clone()));
        row.insert("line1".to_string(), datasources::Value::from(self.line1.clone()));
        row.insert("line2".to_string(), datasources::Value::from(self.line2.clone()));
        row.insert("city".to_string(), datasources::Value::from(self.city.clone()));
        row.insert("region".to_string(), datasources::Value::from(self.region.clone()));
        row.insert("postal_code".to_string(), datasources::Value::from(self.postal_code.clone()));
        row.insert("country".to_string(), datasources::Value::from(self.country.clone()));
        row.insert("address_type_name".to_string(), datasources::Value::from(self.address_type_name.clone()));
        row.insert("description".to_string(), datasources::Value::from(self.description.clone()));
        row
    }
}

impl SchemaObject for AddressType {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_datetime(from, "updated", cells)?;
        self.version = datasources::assign_binary(from, "version", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        self.description = datasources::assign_string_opt(from, "description", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row.insert("description".to_string(), datasources::Value::from(self.description.clone()));
        row
    }
}

impl SchemaObject for Contact {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_datetime(from, "updated", cells)?;
        self.version = datasources::assign_binary(from, "version", cells)?;
        self.first_name = datasources::assign_string(from, "first_name", cells)?;
        self.last_name = datasources::assign_string(from, "last_name", cells)?;
        self.email = datasources::assign_string_opt(from, "email", cells)?;
        self.notes = datasources::assign_string_opt(from, "notes", cells)?;
        self.contact_source_name = datasources::assign_string(from, "contact_source_name", cells)?;
        self.description = datasources::assign_string_opt(from, "description", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("first_name".to_string(), datasources::Value::from(self.first_name.clone()));
        row.insert("last_name".to_string(), datasources::Value::from(self.last_name.clone()));
        row.insert("email".to_string(), datasources::Value::from(self.email.clone()));
        row.insert("notes".to_string(), datasources::Value::from(self.notes.clone()));
        row.insert("contact_source_name".to_string(), datasources::Value::from(self.contact_source_name.clone()));
        row.insert("description".to_string(), datasources::Value::from(self.description.clone()));
        row
    }
    fn nested_payload(&self, name: &str) -> Vec<datasources::Row> {
        match name {
            "addresses" => self.addresses.iter().map(|item| item.row_with_payloads()).collect(),
            "phones" => self.phones.iter().map(|item| item.row_with_payloads()).collect(),
            "settings" => self
                .settings
                .iter()
                .map(|(key, value)| {
                    let mut row = datasources::Row::new();
                    row.insert("key".to_string(), datasources::Value::from(key.clone()));
                    row.insert("value".to_string(), datasources::Value::from(value.clone()));
                    row
                })
                .collect(),
            "prefs" => self
                .prefs
                .iter()
                .map(|(key, value)| {
                    let mut row = value.row_with_payloads();
                    row.insert("key".to_string(), datasources::Value::from(key.clone()));
                    row
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<datasources::Row>) -> datasources::Result<()> {
        match name {
            "addresses" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = Address::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.addresses = items;
                Ok(())
            }
            "phones" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = Phone::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.phones = items;
                Ok(())
            }
            "settings" => {
                self.settings = rows
                    .into_iter()
                    .filter_map(|row| {
                        let key = row.get("key").or_else(|| row.get("Key"))?.wire_text();
                        let value = row
                            .get("value")
                            .or_else(|| row.get("Value"))
                            .map(datasources::Value::wire_text)
                            .unwrap_or_default();
                        Some((key, value))
                    })
                    .collect();
                Ok(())
            }
            "prefs" => {
                let mut items = std::collections::HashMap::new();
                for row in rows {
                    let key = row
                        .get("key")
                        .or_else(|| row.get("Key"))
                        .map(datasources::Value::wire_text)
                        .unwrap_or_default();
                    let mut item = LocalePreference::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.insert(key, item);
                }
                self.prefs = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &datasources::Row) -> datasources::Result<()> {
        if let Some(cell) = row.get("addresses") {
            self.apply_nested("addresses", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("phones") {
            self.apply_nested("phones", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("settings") {
            self.apply_nested("settings", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("prefs") {
            self.apply_nested("prefs", datasources::decode_rows(Some(cell)))?;
        }
        Ok(())
    }

    fn merge_payloads(&self, row: &mut datasources::Row) {
        let nested = SchemaObject::nested_payload(self, "addresses");
        if !nested.is_empty() {
            row.insert("addresses".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "phones");
        if !nested.is_empty() {
            row.insert("phones".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "settings");
        if !nested.is_empty() {
            row.insert("settings".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "prefs");
        if !nested.is_empty() {
            row.insert("prefs".to_string(), datasources::encode_rows(&nested));
        }
    }
}

impl SchemaObject for Phone {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_datetime(from, "updated", cells)?;
        self.version = datasources::assign_binary(from, "version", cells)?;
        self.contact_id = datasources::assign_i32(from, "contact_id", cells)?;
        self.number = datasources::assign_string(from, "number", cells)?;
        self.label = datasources::assign_string_opt(from, "label", cells)?;
        self.phone_type_name = datasources::assign_string(from, "phone_type_name", cells)?;
        self.description = datasources::assign_string_opt(from, "description", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("contact_id".to_string(), datasources::Value::from(self.contact_id.clone()));
        row.insert("number".to_string(), datasources::Value::from(self.number.clone()));
        row.insert("label".to_string(), datasources::Value::from(self.label.clone()));
        row.insert("phone_type_name".to_string(), datasources::Value::from(self.phone_type_name.clone()));
        row.insert("description".to_string(), datasources::Value::from(self.description.clone()));
        row
    }
}

impl SchemaObject for ContactPreference {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_datetime(from, "updated", cells)?;
        self.version = datasources::assign_binary(from, "version", cells)?;
        self.contact_id = datasources::assign_i32(from, "contact_id", cells)?;
        self.key = datasources::assign_string(from, "key", cells)?;
        self.locale = datasources::assign_string(from, "locale", cells)?;
        self.timezone = datasources::assign_string(from, "timezone", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("contact_id".to_string(), datasources::Value::from(self.contact_id.clone()));
        row.insert("key".to_string(), datasources::Value::from(self.key.clone()));
        row.insert("locale".to_string(), datasources::Value::from(self.locale.clone()));
        row.insert("timezone".to_string(), datasources::Value::from(self.timezone.clone()));
        row
    }
}

impl SchemaObject for LocalePreference {
}

impl SchemaObject for ContactChangeLog {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.occurred_at = datasources::assign_datetime(from, "occurred_at", cells)?;
        self.contact_id = datasources::assign_i32(from, "contact_id", cells)?;
        self.changed_by = datasources::assign_string(from, "changed_by", cells)?;
        self.change_summary = datasources::assign_string(from, "change_summary", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("occurred_at".to_string(), datasources::Value::from(self.occurred_at.clone()));
        row.insert("contact_id".to_string(), datasources::Value::from(self.contact_id.clone()));
        row.insert("changed_by".to_string(), datasources::Value::from(self.changed_by.clone()));
        row.insert("change_summary".to_string(), datasources::Value::from(self.change_summary.clone()));
        row
    }
}

impl SchemaObject for ContactGroup {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_datetime(from, "updated", cells)?;
        self.version = datasources::assign_binary(from, "version", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        self.description = datasources::assign_string_opt(from, "description", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row.insert("description".to_string(), datasources::Value::from(self.description.clone()));
        row
    }
    fn nested_payload(&self, name: &str) -> Vec<datasources::Row> {
        match name {
            "members" => self.members.iter().map(|item| item.row_with_payloads()).collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<datasources::Row>) -> datasources::Result<()> {
        match name {
            "members" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = Contact::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.members = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &datasources::Row) -> datasources::Result<()> {
        if let Some(cell) = row.get("members") {
            self.apply_nested("members", datasources::decode_rows(Some(cell)))?;
        }
        Ok(())
    }

    fn merge_payloads(&self, row: &mut datasources::Row) {
        let nested = SchemaObject::nested_payload(self, "members");
        if !nested.is_empty() {
            row.insert("members".to_string(), datasources::encode_rows(&nested));
        }
    }
}

impl SchemaObject for ContactGroupMember {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_datetime(from, "updated", cells)?;
        self.version = datasources::assign_binary(from, "version", cells)?;
        self.contact_id = datasources::assign_i32(from, "contact_id", cells)?;
        self.contact_group_id = datasources::assign_i32(from, "contact_group_id", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("contact_id".to_string(), datasources::Value::from(self.contact_id.clone()));
        row.insert("contact_group_id".to_string(), datasources::Value::from(self.contact_group_id.clone()));
        row
    }
}

impl SchemaObject for ContactSetting {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_datetime(from, "updated", cells)?;
        self.version = datasources::assign_binary(from, "version", cells)?;
        self.contact_id = datasources::assign_i32(from, "contact_id", cells)?;
        self.key = datasources::assign_string(from, "key", cells)?;
        self.value = datasources::assign_string(from, "value", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("contact_id".to_string(), datasources::Value::from(self.contact_id.clone()));
        row.insert("key".to_string(), datasources::Value::from(self.key.clone()));
        row.insert("value".to_string(), datasources::Value::from(self.value.clone()));
        row
    }
}

impl SchemaObject for ContactSource {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_datetime(from, "updated", cells)?;
        self.version = datasources::assign_binary(from, "version", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        self.description = datasources::assign_string_opt(from, "description", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row.insert("description".to_string(), datasources::Value::from(self.description.clone()));
        row
    }
}

impl SchemaObject for LegacyContact {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.key = datasources::assign_string(from, "key", cells)?;
        self.first_name = datasources::assign_string(from, "first_name", cells)?;
        self.last_name = datasources::assign_string(from, "last_name", cells)?;
        self.email = datasources::assign_string_opt(from, "email", cells)?;
        self.imported_at = datasources::assign_datetime_opt(from, "imported_at", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("key".to_string(), datasources::Value::from(self.key.clone()));
        row.insert("first_name".to_string(), datasources::Value::from(self.first_name.clone()));
        row.insert("last_name".to_string(), datasources::Value::from(self.last_name.clone()));
        row.insert("email".to_string(), datasources::Value::from(self.email.clone()));
        row.insert("imported_at".to_string(), datasources::Value::from(self.imported_at.clone()));
        row
    }
}

impl SchemaObject for PhoneType {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_datetime(from, "updated", cells)?;
        self.version = datasources::assign_binary(from, "version", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        self.description = datasources::assign_string_opt(from, "description", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row.insert("description".to_string(), datasources::Value::from(self.description.clone()));
        row
    }
}

