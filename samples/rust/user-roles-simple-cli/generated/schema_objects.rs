use datasources::SchemaObject;
use super::*;

impl SchemaObject for Group {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_binary(from, "updated", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        self.description = datasources::assign_string(from, "description", cells)?;
        self.is_enabled = datasources::assign_bool(from, "is_enabled", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row.insert("description".to_string(), datasources::Value::from(self.description.clone()));
        row.insert("is_enabled".to_string(), datasources::Value::from(self.is_enabled.clone()));
        row
    }
}

impl SchemaObject for Role {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_binary(from, "updated", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        self.description = datasources::assign_string(from, "description", cells)?;
        self.is_enabled = datasources::assign_bool(from, "is_enabled", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row.insert("description".to_string(), datasources::Value::from(self.description.clone()));
        row.insert("is_enabled".to_string(), datasources::Value::from(self.is_enabled.clone()));
        row
    }
}

impl SchemaObject for UserBase {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_binary(from, "updated", cells)?;
        self.username = datasources::assign_string(from, "username", cells)?;
        self.password = datasources::assign_string(from, "password", cells)?;
        self.is_enabled = datasources::assign_bool(from, "is_enabled", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("username".to_string(), datasources::Value::from(self.username.clone()));
        row.insert("password".to_string(), datasources::Value::from(self.password.clone()));
        row.insert("is_enabled".to_string(), datasources::Value::from(self.is_enabled.clone()));
        row
    }
}

impl SchemaObject for UserGroup {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_binary(from, "updated", cells)?;
        self.user_id = datasources::assign_i32(from, "user_id", cells)?;
        self.group_id = datasources::assign_i32(from, "group_id", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("user_id".to_string(), datasources::Value::from(self.user_id.clone()));
        row.insert("group_id".to_string(), datasources::Value::from(self.group_id.clone()));
        row
    }
}

impl SchemaObject for UserRole {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.uuid = datasources::assign_uuid(from, "uuid", cells)?;
        self.created = datasources::assign_datetime(from, "created", cells)?;
        self.updated = datasources::assign_binary(from, "updated", cells)?;
        self.user_id = datasources::assign_i32(from, "user_id", cells)?;
        self.role_id = datasources::assign_i32(from, "role_id", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("uuid".to_string(), datasources::Value::from(self.uuid.clone()));
        row.insert("created".to_string(), datasources::Value::from(self.created.clone()));
        row.insert("updated".to_string(), datasources::Value::from(self.updated.clone()));
        row.insert("user_id".to_string(), datasources::Value::from(self.user_id.clone()));
        row.insert("role_id".to_string(), datasources::Value::from(self.role_id.clone()));
        row
    }
}

