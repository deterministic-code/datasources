use datasources::SchemaObject;
use super::*;

impl SchemaObject for BadgeAlias {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.parent_badge_id = datasources::assign_uuid(from, "parent_badge_id", cells)?;
        self.parent_code = datasources::assign_string(from, "parent_code", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("parent_badge_id".to_string(), datasources::Value::from(self.parent_badge_id.clone()));
        row.insert("parent_code".to_string(), datasources::Value::from(self.parent_code.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row
    }
}

impl SchemaObject for BadgeNode {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.parent_badge_id = datasources::assign_uuid(from, "parent_badge_id", cells)?;
        self.parent_code = datasources::assign_string(from, "parent_code", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("parent_badge_id".to_string(), datasources::Value::from(self.parent_badge_id.clone()));
        row.insert("parent_code".to_string(), datasources::Value::from(self.parent_code.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row
    }
}

impl SchemaObject for BadgeSetting {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.parent_badge_id = datasources::assign_uuid(from, "parent_badge_id", cells)?;
        self.parent_code = datasources::assign_string(from, "parent_code", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        self.value = datasources::assign_string(from, "value", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("parent_badge_id".to_string(), datasources::Value::from(self.parent_badge_id.clone()));
        row.insert("parent_code".to_string(), datasources::Value::from(self.parent_code.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row.insert("value".to_string(), datasources::Value::from(self.value.clone()));
        row
    }
}

impl SchemaObject for BadgeView {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.badge_id = datasources::assign_uuid(from, "badge_id", cells)?;
        self.code = datasources::assign_string(from, "code", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("badge_id".to_string(), datasources::Value::from(self.badge_id.clone()));
        row.insert("code".to_string(), datasources::Value::from(self.code.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row
    }
    fn nested_payload(&self, name: &str) -> Vec<datasources::Row> {
        match name {
            "aliases" => self.aliases.iter().map(|item| item.row_with_payloads()).collect(),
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
            "nodes" => self.nodes.iter().map(|item| item.row_with_payloads()).collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<datasources::Row>) -> datasources::Result<()> {
        match name {
            "aliases" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = BadgeAlias::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.aliases = items;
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
            "nodes" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = BadgeNode::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.nodes = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &datasources::Row) -> datasources::Result<()> {
        if let Some(cell) = row.get("aliases") {
            self.apply_nested("aliases", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("settings") {
            self.apply_nested("settings", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("nodes") {
            self.apply_nested("nodes", datasources::decode_rows(Some(cell)))?;
        }
        Ok(())
    }

    fn merge_payloads(&self, row: &mut datasources::Row) {
        let nested = SchemaObject::nested_payload(self, "aliases");
        if !nested.is_empty() {
            row.insert("aliases".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "settings");
        if !nested.is_empty() {
            row.insert("settings".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "nodes");
        if !nested.is_empty() {
            row.insert("nodes".to_string(), datasources::encode_rows(&nested));
        }
    }
}

impl SchemaObject for Category {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.parent_category_id = datasources::assign_i32_opt(from, "parent_category_id", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("parent_category_id".to_string(), datasources::Value::from(self.parent_category_id.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row
    }
}

impl SchemaObject for CategoryTree {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.parent_category_id = datasources::assign_i32_opt(from, "parent_category_id", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("parent_category_id".to_string(), datasources::Value::from(self.parent_category_id.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row
    }
    fn nested_payload(&self, name: &str) -> Vec<datasources::Row> {
        match name {
            "children" => self.children.iter().map(|item| item.row_with_payloads()).collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<datasources::Row>) -> datasources::Result<()> {
        match name {
            "children" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = CategoryTree::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.children = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &datasources::Row) -> datasources::Result<()> {
        if let Some(cell) = row.get("children") {
            self.apply_nested("children", datasources::decode_rows(Some(cell)))?;
        }
        Ok(())
    }

    fn merge_payloads(&self, row: &mut datasources::Row) {
        let nested = SchemaObject::nested_payload(self, "children");
        if !nested.is_empty() {
            row.insert("children".to_string(), datasources::encode_rows(&nested));
        }
    }
}

impl SchemaObject for Node {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.value = datasources::assign_string(from, "value", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("value".to_string(), datasources::Value::from(self.value.clone()));
        row
    }
}

impl SchemaObject for NodeEdge {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.from_node_id = datasources::assign_i32(from, "from_node_id", cells)?;
        self.to_node_id = datasources::assign_i32(from, "to_node_id", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("from_node_id".to_string(), datasources::Value::from(self.from_node_id.clone()));
        row.insert("to_node_id".to_string(), datasources::Value::from(self.to_node_id.clone()));
        row
    }
}

impl SchemaObject for NodeGraph {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.value = datasources::assign_string(from, "value", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("value".to_string(), datasources::Value::from(self.value.clone()));
        row
    }
    fn nested_payload(&self, name: &str) -> Vec<datasources::Row> {
        match name {
            "edges" => self.edges.iter().map(|item| item.row_with_payloads()).collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<datasources::Row>) -> datasources::Result<()> {
        match name {
            "edges" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = NodeGraph::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.edges = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &datasources::Row) -> datasources::Result<()> {
        if let Some(cell) = row.get("edges") {
            self.apply_nested("edges", datasources::decode_rows(Some(cell)))?;
        }
        Ok(())
    }

    fn merge_payloads(&self, row: &mut datasources::Row) {
        let nested = SchemaObject::nested_payload(self, "edges");
        if !nested.is_empty() {
            row.insert("edges".to_string(), datasources::encode_rows(&nested));
        }
    }
}

impl SchemaObject for RegionCategory {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.region_id = datasources::assign_i32(from, "region_id", cells)?;
        self.category_id = datasources::assign_i32(from, "category_id", cells)?;
        self.parent_region_id = datasources::assign_i32_opt(from, "parent_region_id", cells)?;
        self.parent_category_id = datasources::assign_i32_opt(from, "parent_category_id", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("region_id".to_string(), datasources::Value::from(self.region_id.clone()));
        row.insert("category_id".to_string(), datasources::Value::from(self.category_id.clone()));
        row.insert("parent_region_id".to_string(), datasources::Value::from(self.parent_region_id.clone()));
        row.insert("parent_category_id".to_string(), datasources::Value::from(self.parent_category_id.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row
    }
}

impl SchemaObject for RegionCategoryTree {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.region_id = datasources::assign_i32(from, "region_id", cells)?;
        self.category_id = datasources::assign_i32(from, "category_id", cells)?;
        self.parent_region_id = datasources::assign_i32_opt(from, "parent_region_id", cells)?;
        self.parent_category_id = datasources::assign_i32_opt(from, "parent_category_id", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("region_id".to_string(), datasources::Value::from(self.region_id.clone()));
        row.insert("category_id".to_string(), datasources::Value::from(self.category_id.clone()));
        row.insert("parent_region_id".to_string(), datasources::Value::from(self.parent_region_id.clone()));
        row.insert("parent_category_id".to_string(), datasources::Value::from(self.parent_category_id.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row
    }
    fn nested_payload(&self, name: &str) -> Vec<datasources::Row> {
        match name {
            "children" => self.children.iter().map(|item| item.row_with_payloads()).collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<datasources::Row>) -> datasources::Result<()> {
        match name {
            "children" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = RegionCategoryTree::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.children = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &datasources::Row) -> datasources::Result<()> {
        if let Some(cell) = row.get("children") {
            self.apply_nested("children", datasources::decode_rows(Some(cell)))?;
        }
        Ok(())
    }

    fn merge_payloads(&self, row: &mut datasources::Row) {
        let nested = SchemaObject::nested_payload(self, "children");
        if !nested.is_empty() {
            row.insert("children".to_string(), datasources::encode_rows(&nested));
        }
    }
}

impl SchemaObject for WardAlias {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.parent_region_id = datasources::assign_i32(from, "parent_region_id", cells)?;
        self.parent_ward_id = datasources::assign_i32(from, "parent_ward_id", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("parent_region_id".to_string(), datasources::Value::from(self.parent_region_id.clone()));
        row.insert("parent_ward_id".to_string(), datasources::Value::from(self.parent_ward_id.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row
    }
}

impl SchemaObject for WardNode {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.parent_region_id = datasources::assign_i32(from, "parent_region_id", cells)?;
        self.parent_ward_id = datasources::assign_i32(from, "parent_ward_id", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("parent_region_id".to_string(), datasources::Value::from(self.parent_region_id.clone()));
        row.insert("parent_ward_id".to_string(), datasources::Value::from(self.parent_ward_id.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row
    }
}

impl SchemaObject for WardSetting {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.id = datasources::assign_i32(from, "id", cells)?;
        self.parent_region_id = datasources::assign_i32(from, "parent_region_id", cells)?;
        self.parent_ward_id = datasources::assign_i32(from, "parent_ward_id", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        self.value = datasources::assign_string(from, "value", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("id".to_string(), datasources::Value::from(self.id.clone()));
        row.insert("parent_region_id".to_string(), datasources::Value::from(self.parent_region_id.clone()));
        row.insert("parent_ward_id".to_string(), datasources::Value::from(self.parent_ward_id.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row.insert("value".to_string(), datasources::Value::from(self.value.clone()));
        row
    }
}

impl SchemaObject for WardView {
    fn assign_from_row(
        &mut self,
        from: &datasources::Row,
        cells: datasources::AssignCells<'_>,
    ) -> datasources::Result<()> {
        self.region_id = datasources::assign_i32(from, "region_id", cells)?;
        self.ward_id = datasources::assign_i32(from, "ward_id", cells)?;
        self.name = datasources::assign_string(from, "name", cells)?;
        Ok(())
    }

    fn reverse_to_row(&self) -> datasources::Row {
        let mut row = datasources::Row::new();
        row.insert("region_id".to_string(), datasources::Value::from(self.region_id.clone()));
        row.insert("ward_id".to_string(), datasources::Value::from(self.ward_id.clone()));
        row.insert("name".to_string(), datasources::Value::from(self.name.clone()));
        row
    }
    fn nested_payload(&self, name: &str) -> Vec<datasources::Row> {
        match name {
            "aliases" => self.aliases.iter().map(|item| item.row_with_payloads()).collect(),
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
            "nodes" => self.nodes.iter().map(|item| item.row_with_payloads()).collect(),
            _ => Vec::new(),
        }
    }

    fn apply_nested(&mut self, name: &str, rows: Vec<datasources::Row>) -> datasources::Result<()> {
        match name {
            "aliases" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = WardAlias::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.aliases = items;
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
            "nodes" => {
                let mut items = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut item = WardNode::default();
                    item.assign_from_row(&row, &datasources::assigned)?;
                    item.hydrate_payloads(&row)?;
                    items.push(item);
                }
                self.nodes = items;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn hydrate_payloads(&mut self, row: &datasources::Row) -> datasources::Result<()> {
        if let Some(cell) = row.get("aliases") {
            self.apply_nested("aliases", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("settings") {
            self.apply_nested("settings", datasources::decode_rows(Some(cell)))?;
        }
        if let Some(cell) = row.get("nodes") {
            self.apply_nested("nodes", datasources::decode_rows(Some(cell)))?;
        }
        Ok(())
    }

    fn merge_payloads(&self, row: &mut datasources::Row) {
        let nested = SchemaObject::nested_payload(self, "aliases");
        if !nested.is_empty() {
            row.insert("aliases".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "settings");
        if !nested.is_empty() {
            row.insert("settings".to_string(), datasources::encode_rows(&nested));
        }
        let nested = SchemaObject::nested_payload(self, "nodes");
        if !nested.is_empty() {
            row.insert("nodes".to_string(), datasources::encode_rows(&nested));
        }
    }
}

