use crate::datasource_error::DatasourceError;
use crate::enrichment::Enrichment;
use crate::entity::Entity;
use crate::repository::ICRUDRepository;
use crate::result::Result;
use crate::row::Row;
use crate::schema::Schema;
use crate::stored_enrichment::StoredEnrichment;
use crate::value::Value;
use async_trait::async_trait;
use std::any::Any;
use std::collections::HashSet;
use std::sync::Arc;

#[async_trait]
pub trait CreateEnrichmentStrategy<T: Entity = Row>: Send + Sync {
    fn as_any(&self) -> &dyn Any;

    async fn create_children(
        &self,
        writer: Arc<dyn ICRUDRepository>,
        enrichment: &Enrichment,
        parent: &mut T,
    ) -> Result<()>;

    async fn create_linked(
        &self,
        writer: Arc<dyn ICRUDRepository>,
        enrichment: &Enrichment,
        parent: &mut T,
    ) -> Result<()>;
}

pub(crate) fn missing(value: &Value) -> bool {
    matches!(value, Value::Null | Value::Int(0))
        || matches!(value, Value::Text(text) if text.is_empty())
}

pub(crate) fn children<T: Entity, TChild: Entity>(
    enrichment: &Enrichment,
    parent: &T,
    schema: &Schema,
) -> Result<Vec<TChild>> {
    if enrichment.r#type == crate::EnrichmentPropertyType::Dictionary {
        dictionary_children(enrichment, parent, schema)
    } else {
        Ok(parent.related(&enrichment.destination_property))
    }
}

fn dictionary_children<T: Entity, TChild: Entity>(
    enrichment: &Enrichment,
    parent: &T,
    schema: &Schema,
) -> Result<Vec<TChild>> {
    let key_name = enrichment.map_key()?;
    parent
        .payload(&enrichment.destination_property)
        .into_iter()
        .map(|row| {
            let mut child = TChild::default();
            let key = row
                .get(key_name)
                .cloned()
                .or_else(|| row.get("key").cloned())
                .unwrap_or(Value::Null);
            set(&mut child, key_name, key)?;
            if let Some(select) = enrichment.related_property.as_deref() {
                let value = row.get(select).cloned().unwrap_or(Value::Null);
                set(&mut child, select, value)?;
            } else {
                for name in enrichment.value_columns(schema)? {
                    if let Some(cell) = row.get(&name).cloned() {
                        set(&mut child, &name, cell)?;
                    }
                }
            }
            Ok(child)
        })
        .collect()
}

pub(crate) fn dict_key<TChild: Entity>(child: &TChild, key_name: &str) -> String {
    child
        .cell(key_name)
        .map(|value| value.wire_text())
        .unwrap_or_default()
}

pub(crate) fn set<T: Entity>(item: &mut T, name: &str, value: Value) -> Result<()> {
    item.set_cell(name, value)
}

pub(crate) fn object_sources<T: Entity>(entries: &[StoredEnrichment<T>]) -> Vec<String> {
    entries
        .iter()
        .filter(|entry| {
            entry.enrichment.r#type == crate::EnrichmentPropertyType::Object
                && entry.enrichment.association.is_none()
        })
        .map(|entry| entry.enrichment.source_property.clone())
        .collect()
}

pub(crate) fn mapped_sources<T: Entity>(
    entries: &[StoredEnrichment<T>],
    column: impl Fn(&str) -> String,
) -> Vec<(String, String)> {
    object_sources(entries)
        .into_iter()
        .map(|source| {
            let mapped = column(&source);
            (source, mapped)
        })
        .collect()
}

pub(crate) fn sources<T: Entity>(
    entries: &[StoredEnrichment<T>],
    column: impl Fn(&str) -> String,
) -> HashSet<String> {
    mapped_sources(entries, column)
        .into_iter()
        .flat_map(|(source, mapped)| [source, mapped])
        .collect()
}

pub(crate) fn destination<T: Entity>(entries: &[StoredEnrichment<T>], name: &str) -> bool {
    entries
        .iter()
        .any(|entry| entry.enrichment.destination_property == name)
}

pub(crate) async fn lookup<T: Entity>(
    entries: &[StoredEnrichment<T>],
    items: &mut [T],
    record: &mut Row,
    schema: &Schema,
    columns: &[(String, String)],
) -> Result<()> {
    for (source, mapped) in columns {
        if !record.get(source).is_some_and(|value| !missing(value)) {
            if let Some(value) = record.get(mapped).cloned().filter(|value| !missing(value)) {
                record.insert(source.clone(), value);
            }
        }
    }
    resolve_lookups(entries, items, record, schema).await?;
    for (source, mapped) in columns {
        if record.get(source).is_some_and(|value| !missing(value)) && mapped != source {
            record.remove(mapped);
        }
    }
    Ok(())
}

pub(crate) async fn resolve_lookups<T: Entity>(
    entries: &[StoredEnrichment<T>],
    items: &mut [T],
    record: &mut Row,
    schema: &Schema,
) -> Result<()> {
    for entry in entries {
        let enrichment = &entry.enrichment;
        if let (Some(related), true) = (
            enrichment.related_property.as_deref(),
            enrichment.association.is_some(),
        ) {
            resolve_linked(entry, items, related).await?;
        }
    }
    if items.is_empty() {
        return Ok(());
    }
    for item in items.iter() {
        for entry in entries {
            let enrichment = &entry.enrichment;
            if enrichment.r#type != crate::EnrichmentPropertyType::Object {
                continue;
            }
            if enrichment.association.is_some() || enrichment.related_property.is_some() {
                continue;
            }
            let id = item
                .payload(&enrichment.destination_property)
                .into_iter()
                .next()
                .and_then(|row| row.get(&enrichment.related_key).cloned())
                .filter(|value| !missing(value));
            match id {
                Some(id) => set(record, &enrichment.source_property, id)?,
                None if source_nullable(schema, &enrichment.source_property) => {
                    set(record, &enrichment.source_property, Value::Null)?;
                }
                None => {}
            }
        }
    }
    for entry in entries {
        let enrichment = &entry.enrichment;
        let Some(related) = enrichment.related_property.as_deref() else {
            continue;
        };
        if enrichment.association.is_some() {
            continue;
        }
        if enrichment.r#type != crate::EnrichmentPropertyType::Object {
            continue;
        }
        let dest = &enrichment.destination_property;
        if record
            .get(&enrichment.source_property)
            .is_some_and(|value| !missing(value))
        {
            continue;
        }
        let Some(name) = record.get(dest).cloned().filter(|value| !missing(value)) else {
            if schema
                .columns
                .get(dest)
                .is_some_and(|column| !column.nullable)
            {
                return Err(DatasourceError::message(format!("Unknown {dest}")));
            }
            continue;
        };
        let found = entry
            .lookup(related, name.clone(), &enrichment.related_key)
            .await?;
        let id = found.filter(|value| !missing(value)).ok_or_else(|| {
            DatasourceError::message(format!("Unknown {dest} \"{}\"", name.wire_text()))
        })?;
        set(record, &enrichment.source_property, id)?;
    }
    Ok(())
}

fn source_nullable(schema: &Schema, name: &str) -> bool {
    schema
        .columns
        .get(name)
        .is_some_and(|column| column.nullable)
}

/// Fills the missing related keys of every item's linked rows from their names, with one
/// batched lookup per enrichment instead of one per row.
async fn resolve_linked<T: Entity>(
    entry: &StoredEnrichment<T>,
    items: &mut [T],
    related: &str,
) -> Result<()> {
    let enrichment = &entry.enrichment;
    let needs_key = |row: &Row| {
        !row.get(&enrichment.related_key)
            .is_some_and(|value| !missing(value))
    };
    let mut payloads: Vec<Vec<Row>> = Vec::with_capacity(items.len());
    let mut names: Vec<Value> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for item in items.iter() {
        let rows = item.payload(&enrichment.destination_property);
        for row in rows.iter().filter(|row| needs_key(row)) {
            if let Some(name) = row.get(related).cloned().filter(|value| !missing(value)) {
                if seen.insert(name.wire_text()) {
                    names.push(name);
                }
            }
        }
        payloads.push(rows);
    }
    if names.is_empty() {
        return Ok(());
    }
    let found = entry
        .lookup_batch(related, &names, &enrichment.related_key)
        .await?;
    for (item, mut rows) in items.iter_mut().zip(payloads) {
        let mut changed = false;
        for row in &mut rows {
            if !needs_key(row) {
                continue;
            }
            let Some(name) = row.get(related).cloned().filter(|value| !missing(value)) else {
                continue;
            };
            let id = found
                .get(&name.wire_text())
                .cloned()
                .filter(|value| !missing(value))
                .ok_or_else(|| {
                    DatasourceError::message(format!(
                        "Unknown {} \"{}\"",
                        enrichment.destination_property,
                        name.wire_text()
                    ))
                })?;
            row.insert(enrichment.related_key.clone(), id);
            changed = true;
        }
        if changed {
            item.set_payload(&enrichment.destination_property, rows)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::converters::{RowTypeConverter, TypeConverter};
    use crate::schema::Schema;
    use std::collections::HashMap;

    struct Flag;

    impl TypeConverter<Value, Value> for Flag {
        fn convert(&self, from: &Value) -> Result<Value> {
            Ok(Value::Bool(matches!(from, Value::Int(1))))
        }

        fn reverse_convert(&self, to: &Value) -> Result<Value> {
            Ok(to.clone())
        }
    }

    struct FlagToLong;

    impl TypeConverter<Value, Value> for FlagToLong {
        fn convert(&self, from: &Value) -> Result<Value> {
            Ok(Value::Int(if matches!(from, Value::Bool(true)) { 1 } else { 0 }))
        }

        fn reverse_convert(&self, to: &Value) -> Result<Value> {
            Ok(to.clone())
        }
    }

    #[tokio::test]
    async fn lookup_restores_property_keys_then_reverse_convert() {
        let columns = [("Type".into(), "type_id".into())];
        let mut items: [Row; 0] = [];
        let mut record = Row::from([
            ("type_id".into(), Value::Int(7)),
            ("Active".into(), Value::Bool(true)),
        ]);
        lookup::<Row>(&[], &mut items, &mut record, Schema::empty(), &columns)
            .await
            .unwrap();
        assert_eq!(record.get("Type"), Some(&Value::Int(7)));
        assert!(!record.contains_key("type_id"));
        let converter = RowTypeConverter::from({
                crate::converters::row_type_converters_from([
                    (
                        "bool",
                        "i64",
                        Box::new(FlagToLong) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
                    ),
                    (
                        "i64",
                        "bool",
                        Box::new(Flag) as Box<dyn TypeConverter<Value, Value> + Send + Sync>,
                    ),
                ])
            },
            &HashMap::from([
                ("Type".into(), "integer".into()),
                ("Active".into(), "boolean".into()),
            ]),
        );
        let converted = converter.reverse_convert(&record).unwrap();
        assert_eq!(converted["Active"], Value::Int(1));
        assert_eq!(converted["Type"], Value::Int(7));
    }
}
