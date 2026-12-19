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
        self.contact_id = datasources::assign_i32(from, "contact_id", cells)?;
        self.display_name = datasources::assign_string(from, "display_name", cells)?;
        self.line_1 = datasources::assign_string(from, "line_1", cells)?;
        self.line_2 = datasources::assign_string(from, "line_2", cells)?;
        self.line_3 = datasources::assign_string(from, "line_3", cells)?;
        self.neighborhood = datasources::assign_string(from, "neighborhood", cells)?;
        self.district = datasources::assign_string(from, "district", cells)?;
        self.city = datasources::assign_string(from, "city", cells)?;
        self.state_province = datasources::assign_string(from, "state_province", cells)?;
        self.postal_code = datasources::assign_string(from, "postal_code", cells)?;
        self.country_code = datasources::assign_string(from, "country_code", cells)?;
        self.formatted_address = datasources::assign_string(from, "formatted_address", cells)?;
        self.latitude = datasources::assign_i32_opt(from, "latitude", cells)?;
        self.longitude = datasources::assign_i32_opt(from, "longitude", cells)?;
        self.is_primary = datasources::assign_bool(from, "is_primary", cells)?;
        self.address_type_name = datasources::assign_string(from, "address_type_name", cells)?;
        self.description = datasources::assign_string(from, "description", cells)?;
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
        row.insert("display_name".to_string(), datasources::Value::from(self.display_name.clone()));
        row.insert("line_1".to_string(), datasources::Value::from(self.line_1.clone()));
        row.insert("line_2".to_string(), datasources::Value::from(self.line_2.clone()));
        row.insert("line_3".to_string(), datasources::Value::from(self.line_3.clone()));
        row.insert("neighborhood".to_string(), datasources::Value::from(self.neighborhood.clone()));
        row.insert("district".to_string(), datasources::Value::from(self.district.clone()));
        row.insert("city".to_string(), datasources::Value::from(self.city.clone()));
        row.insert("state_province".to_string(), datasources::Value::from(self.state_province.clone()));
        row.insert("postal_code".to_string(), datasources::Value::from(self.postal_code.clone()));
        row.insert("country_code".to_string(), datasources::Value::from(self.country_code.clone()));
        row.insert("formatted_address".to_string(), datasources::Value::from(self.formatted_address.clone()));
        row.insert("latitude".to_string(), datasources::Value::from(self.latitude.clone()));
        row.insert("longitude".to_string(), datasources::Value::from(self.longitude.clone()));
        row.insert("is_primary".to_string(), datasources::Value::from(self.is_primary.clone()));
        row.insert("address_type_name".to_string(), datasources::Value::from(self.address_type_name.clone()));
        row.insert("description".to_string(), datasources::Value::from(self.description.clone()));
        row
    }
    fn nested_payload(&self, name: &str) -> Vec<datasources::Row> {
        match name {
            "attributes" => self
                .attributes
                .iter()
                .map(|(key, value)| {
                    let mut row = datasources::Row::new();
                    row.insert("key".to_string(), datasources::Value::from(key.clone()));
                    row.insert("value".to_string(), datasources::Value::from(value.clone()));
                    row
                })
                .collect(),
            "labels" => self.labels.iter().map(|item| item.row_with_payloads()).collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<datasources::Row>) -> datasources::Result<()> {
        match name {
            "attributes" => {
                self.attributes = rows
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
            "labels" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = Label::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.labels = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &datasources::Row) -> datasources::Result<()> {
        if let Some(cell) = row.get("attributes") {
            self.apply_nested("attributes", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("labels") {
            self.apply_nested("labels", datasources::decode_rows(Some(cell)))?;
        }
        Ok(())
    }

    fn merge_payloads(&self, row: &mut datasources::Row) {
        let nested = SchemaObject::nested_payload(self, "attributes");
        if !nested.is_empty() {
            row.insert("attributes".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "labels");
        if !nested.is_empty() {
            row.insert("labels".to_string(), datasources::encode_rows(&nested));
        }
    }
}

impl SchemaObject for Label {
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
        self.description = datasources::assign_string(from, "description", cells)?;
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

impl SchemaObject for AddressAttribute {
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
        self.address_id = datasources::assign_i32(from, "address_id", cells)?;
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
        row.insert("address_id".to_string(), datasources::Value::from(self.address_id.clone()));
        row.insert("key".to_string(), datasources::Value::from(self.key.clone()));
        row.insert("value".to_string(), datasources::Value::from(self.value.clone()));
        row
    }
}

impl SchemaObject for AddressLabel {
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
        self.address_id = datasources::assign_i32(from, "address_id", cells)?;
        self.label_id = datasources::assign_i32(from, "label_id", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("address_id".to_string(), datasources::Value::from(self.address_id.clone()));
        row.insert("label_id".to_string(), datasources::Value::from(self.label_id.clone()));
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
        self.description = datasources::assign_string(from, "description", cells)?;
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
        self.name = datasources::assign_string(from, "name", cells)?;
        self.given_name = datasources::assign_string(from, "given_name", cells)?;
        self.additional_name = datasources::assign_string(from, "additional_name", cells)?;
        self.pronunciation = datasources::assign_string(from, "pronunciation", cells)?;
        self.family_name = datasources::assign_string(from, "family_name", cells)?;
        self.nick_name = datasources::assign_string(from, "nick_name", cells)?;
        self.job_title = datasources::assign_string(from, "job_title", cells)?;
        self.organization = datasources::assign_string(from, "organization", cells)?;
        self.is_starred = datasources::assign_bool(from, "is_starred", cells)?;
        self.is_favorite = datasources::assign_bool(from, "is_favorite", cells)?;
        self.is_deleted = datasources::assign_bool(from, "is_deleted", cells)?;
        self.gender_type_name = datasources::assign_string(from, "gender_type_name", cells)?;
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
        row.insert("given_name".to_string(), datasources::Value::from(self.given_name.clone()));
        row.insert("additional_name".to_string(), datasources::Value::from(self.additional_name.clone()));
        row.insert("pronunciation".to_string(), datasources::Value::from(self.pronunciation.clone()));
        row.insert("family_name".to_string(), datasources::Value::from(self.family_name.clone()));
        row.insert("nick_name".to_string(), datasources::Value::from(self.nick_name.clone()));
        row.insert("job_title".to_string(), datasources::Value::from(self.job_title.clone()));
        row.insert("organization".to_string(), datasources::Value::from(self.organization.clone()));
        row.insert("is_starred".to_string(), datasources::Value::from(self.is_starred.clone()));
        row.insert("is_favorite".to_string(), datasources::Value::from(self.is_favorite.clone()));
        row.insert("is_deleted".to_string(), datasources::Value::from(self.is_deleted.clone()));
        row.insert("gender_type_name".to_string(), datasources::Value::from(self.gender_type_name.clone()));
        row
    }
    fn nested_payload(&self, name: &str) -> Vec<datasources::Row> {
        match name {
            "addresses" => self.addresses.iter().map(|item| item.row_with_payloads()).collect(),
            "emails" => self.emails.iter().map(|item| item.row_with_payloads()).collect(),
            "phones" => self.phones.iter().map(|item| item.row_with_payloads()).collect(),
            "attributes" => self
                .attributes
                .iter()
                .map(|(key, value)| {
                    let mut row = datasources::Row::new();
                    row.insert("key".to_string(), datasources::Value::from(key.clone()));
                    row.insert("value".to_string(), datasources::Value::from(value.clone()));
                    row
                })
                .collect(),
            "labels" => self.labels.iter().map(|item| item.row_with_payloads()).collect(),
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
            "emails" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = Email::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.emails = items;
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
            "attributes" => {
                self.attributes = rows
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
            "labels" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = Label::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.labels = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &datasources::Row) -> datasources::Result<()> {
        if let Some(cell) = row.get("addresses") {
            self.apply_nested("addresses", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("emails") {
            self.apply_nested("emails", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("phones") {
            self.apply_nested("phones", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("attributes") {
            self.apply_nested("attributes", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("labels") {
            self.apply_nested("labels", datasources::decode_rows(Some(cell)))?;
        }
        Ok(())
    }

    fn merge_payloads(&self, row: &mut datasources::Row) {
        let nested = SchemaObject::nested_payload(self, "addresses");
        if !nested.is_empty() {
            row.insert("addresses".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "emails");
        if !nested.is_empty() {
            row.insert("emails".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "phones");
        if !nested.is_empty() {
            row.insert("phones".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "attributes");
        if !nested.is_empty() {
            row.insert("attributes".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "labels");
        if !nested.is_empty() {
            row.insert("labels".to_string(), datasources::encode_rows(&nested));
        }
    }
}

impl SchemaObject for Email {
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
        self.address = datasources::assign_string(from, "address", cells)?;
        self.display_name = datasources::assign_string(from, "display_name", cells)?;
        self.is_primary = datasources::assign_bool(from, "is_primary", cells)?;
        self.email_type_name = datasources::assign_string(from, "email_type_name", cells)?;
        self.description = datasources::assign_string(from, "description", cells)?;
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
        row.insert("address".to_string(), datasources::Value::from(self.address.clone()));
        row.insert("display_name".to_string(), datasources::Value::from(self.display_name.clone()));
        row.insert("is_primary".to_string(), datasources::Value::from(self.is_primary.clone()));
        row.insert("email_type_name".to_string(), datasources::Value::from(self.email_type_name.clone()));
        row.insert("description".to_string(), datasources::Value::from(self.description.clone()));
        row
    }
    fn nested_payload(&self, name: &str) -> Vec<datasources::Row> {
        match name {
            "attributes" => self
                .attributes
                .iter()
                .map(|(key, value)| {
                    let mut row = datasources::Row::new();
                    row.insert("key".to_string(), datasources::Value::from(key.clone()));
                    row.insert("value".to_string(), datasources::Value::from(value.clone()));
                    row
                })
                .collect(),
            "labels" => self.labels.iter().map(|item| item.row_with_payloads()).collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<datasources::Row>) -> datasources::Result<()> {
        match name {
            "attributes" => {
                self.attributes = rows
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
            "labels" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = Label::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.labels = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &datasources::Row) -> datasources::Result<()> {
        if let Some(cell) = row.get("attributes") {
            self.apply_nested("attributes", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("labels") {
            self.apply_nested("labels", datasources::decode_rows(Some(cell)))?;
        }
        Ok(())
    }

    fn merge_payloads(&self, row: &mut datasources::Row) {
        let nested = SchemaObject::nested_payload(self, "attributes");
        if !nested.is_empty() {
            row.insert("attributes".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "labels");
        if !nested.is_empty() {
            row.insert("labels".to_string(), datasources::encode_rows(&nested));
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
        self.display_name = datasources::assign_string(from, "display_name", cells)?;
        self.extention = datasources::assign_string(from, "extention", cells)?;
        self.is_primary = datasources::assign_bool(from, "is_primary", cells)?;
        self.is_verified = datasources::assign_bool(from, "is_verified", cells)?;
        self.phone_type_name = datasources::assign_string(from, "phone_type_name", cells)?;
        self.description = datasources::assign_string(from, "description", cells)?;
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
        row.insert("display_name".to_string(), datasources::Value::from(self.display_name.clone()));
        row.insert("extention".to_string(), datasources::Value::from(self.extention.clone()));
        row.insert("is_primary".to_string(), datasources::Value::from(self.is_primary.clone()));
        row.insert("is_verified".to_string(), datasources::Value::from(self.is_verified.clone()));
        row.insert("phone_type_name".to_string(), datasources::Value::from(self.phone_type_name.clone()));
        row.insert("description".to_string(), datasources::Value::from(self.description.clone()));
        row
    }
    fn nested_payload(&self, name: &str) -> Vec<datasources::Row> {
        match name {
            "attributes" => self
                .attributes
                .iter()
                .map(|(key, value)| {
                    let mut row = datasources::Row::new();
                    row.insert("key".to_string(), datasources::Value::from(key.clone()));
                    row.insert("value".to_string(), datasources::Value::from(value.clone()));
                    row
                })
                .collect(),
            "labels" => self.labels.iter().map(|item| item.row_with_payloads()).collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<datasources::Row>) -> datasources::Result<()> {
        match name {
            "attributes" => {
                self.attributes = rows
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
            "labels" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = Label::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.labels = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &datasources::Row) -> datasources::Result<()> {
        if let Some(cell) = row.get("attributes") {
            self.apply_nested("attributes", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("labels") {
            self.apply_nested("labels", datasources::decode_rows(Some(cell)))?;
        }
        Ok(())
    }

    fn merge_payloads(&self, row: &mut datasources::Row) {
        let nested = SchemaObject::nested_payload(self, "attributes");
        if !nested.is_empty() {
            row.insert("attributes".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "labels");
        if !nested.is_empty() {
            row.insert("labels".to_string(), datasources::encode_rows(&nested));
        }
    }
}

impl SchemaObject for ContactAttribute {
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

impl SchemaObject for ContactLabel {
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
        self.label_id = datasources::assign_i32(from, "label_id", cells)?;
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
        row.insert("label_id".to_string(), datasources::Value::from(self.label_id.clone()));
        row
    }
}

impl SchemaObject for EmailAttribute {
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
        self.email_id = datasources::assign_i32(from, "email_id", cells)?;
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
        row.insert("email_id".to_string(), datasources::Value::from(self.email_id.clone()));
        row.insert("key".to_string(), datasources::Value::from(self.key.clone()));
        row.insert("value".to_string(), datasources::Value::from(self.value.clone()));
        row
    }
}

impl SchemaObject for EmailLabel {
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
        self.email_id = datasources::assign_i32(from, "email_id", cells)?;
        self.label_id = datasources::assign_i32(from, "label_id", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("email_id".to_string(), datasources::Value::from(self.email_id.clone()));
        row.insert("label_id".to_string(), datasources::Value::from(self.label_id.clone()));
        row
    }
}

impl SchemaObject for EmailType {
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
        self.description = datasources::assign_string(from, "description", cells)?;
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

impl SchemaObject for Gender {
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
        self.description = datasources::assign_string(from, "description", cells)?;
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

impl SchemaObject for PhoneAttribute {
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
        self.phone_id = datasources::assign_i32(from, "phone_id", cells)?;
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
        row.insert("phone_id".to_string(), datasources::Value::from(self.phone_id.clone()));
        row.insert("key".to_string(), datasources::Value::from(self.key.clone()));
        row.insert("value".to_string(), datasources::Value::from(self.value.clone()));
        row
    }
}

impl SchemaObject for PhoneLabel {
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
        self.phone_id = datasources::assign_i32(from, "phone_id", cells)?;
        self.label_id = datasources::assign_i32(from, "label_id", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("version".to_string(), datasources::Value::from(self.version.clone()));
        row.insert("phone_id".to_string(), datasources::Value::from(self.phone_id.clone()));
        row.insert("label_id".to_string(), datasources::Value::from(self.label_id.clone()));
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
        self.description = datasources::assign_string(from, "description", cells)?;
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

