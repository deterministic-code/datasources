use crate::enrichment::Enrichment;
use crate::enrichment_property_type::EnrichmentPropertyType;
use crate::enrichment_selection::EnrichmentSelection;
use crate::entity::Entity;
use crate::mappers::Mapper;
use crate::nested_to_object_enrichment_strategy::NestedToObjectEnrichmentStrategy;
use crate::readonly_enrichment_strategy::{distinct_keys, match_key, source_at, ReadonlyEnrichmentStrategy};
use crate::readonly_repository_mapping_options::ReadonlyRepositoryMappingOptions;
use crate::repository::IReadonlyRepository;
use crate::result::Result;
use crate::row::Row;
use crate::schema::Schema;
use crate::statements::{
    NestedSelectBuilder, NestedSelectBuilderOptions, NestedSelectRelation, NestedSelectRelationKind,
    NestedSelectStatement, NestedSelectType,
};
use crate::value::Value;
use crate::{Operator, Where};
use async_trait::async_trait;
use futures_util::TryStreamExt;
use std::collections::HashMap;
use std::sync::Arc;

pub struct FlatToNestedEnrichmentStrategy {
    parent: Arc<dyn IReadonlyRepository>,
    mapper: Option<Arc<dyn Mapper<Vec<Row>, Vec<Row>> + Send + Sync>>,
}

impl FlatToNestedEnrichmentStrategy {
    pub fn new(parent: Arc<dyn IReadonlyRepository>) -> Self {
        Self {
            parent,
            mapper: None,
        }
    }

    pub fn with_mapper(
        parent: Arc<dyn IReadonlyRepository>,
        mapper: Arc<dyn Mapper<Vec<Row>, Vec<Row>> + Send + Sync>,
    ) -> Self {
        Self {
            parent,
            mapper: Some(mapper),
        }
    }
}

#[async_trait]
impl<TRelated: Entity> ReadonlyEnrichmentStrategy<Row, TRelated> for FlatToNestedEnrichmentStrategy {
    async fn apply(
        &self,
        via: Arc<dyn IReadonlyRepository<TRelated>>,
        enrichment: &Enrichment,
        parents: &mut Vec<Row>,
        sources: Option<&[Option<Row>]>,
    ) -> Result<()> {
        let keys = distinct_keys(parents, sources, enrichment);
        if keys.is_empty() {
            return Ok(());
        }
        let built = select_join(&*self.parent, &*via, enrichment, keys);
        let collapse: Arc<dyn ReadonlyEnrichmentStrategy<Row, Row>> = match &self.mapper {
            Some(mapper) => Arc::new(MapJoinRows {
                mapper: Arc::clone(mapper),
            }),
            None => Arc::new(NestedToObjectEnrichmentStrategy::new(built.map.clone())),
        };
        let mut options = ReadonlyRepositoryMappingOptions::default();
        options.enrich = Some(EnrichmentSelection::none());
        options.enrichment = Some(collapse);
        let loaded = self
            .parent
            .read(Some(&built.select), Some(&options))
            .try_collect::<Vec<_>>()
            .await?;
        assign(enrichment, parents, sources, loaded)
    }
}

struct MapJoinRows {
    mapper: Arc<dyn Mapper<Vec<Row>, Vec<Row>> + Send + Sync>,
}

#[async_trait]
impl<TRelated: Entity> ReadonlyEnrichmentStrategy<Row, TRelated> for MapJoinRows {
    async fn apply(
        &self,
        _via: Arc<dyn IReadonlyRepository<TRelated>>,
        _enrichment: &Enrichment,
        parents: &mut Vec<Row>,
        sources: Option<&[Option<Row>]>,
    ) -> Result<()> {
        let rows = sources
            .unwrap_or(&[])
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>();
        *parents = self.mapper.map(rows);
        Ok(())
    }
}

fn select_join<TParent: Entity, TRelated: Entity>(
    parent: &dyn IReadonlyRepository<TParent>,
    via: &dyn IReadonlyRepository<TRelated>,
    enrichment: &Enrichment,
    keys: Vec<Value>,
) -> NestedSelectStatement {
    let parent_name = entity_of(parent);
    let related = columns(via.schema());
    let child_key = if related.iter().any(|name| name == "Id") {
        "Id".to_string()
    } else {
        enrichment.related_key.clone()
    };
    let list = matches!(
        enrichment.r#type,
        EnrichmentPropertyType::List | EnrichmentPropertyType::Dictionary
    );
    let root = NestedSelectType::new(
        parent_name.clone(),
        enrichment.source_property.clone(),
        columns(parent.schema()),
        vec![NestedSelectRelation::new(
            enrichment.destination_property.clone(),
            if list {
                NestedSelectRelationKind::List
            } else {
                NestedSelectRelationKind::Object
            },
            enrichment.source_property.clone(),
            enrichment.related_key.clone(),
            NestedSelectType::new(entity_of(via), child_key, related, vec![]),
        )],
    );
    let where_clause = Where::new(Operator::in_list(
        format!("{}.{}", parent_name, enrichment.source_property),
        keys,
    ));
    NestedSelectBuilder::build(
        &root,
        NestedSelectBuilderOptions {
            where_clause: Some(&where_clause),
            ..NestedSelectBuilderOptions::default()
        },
    )
}

fn assign(
    enrichment: &Enrichment,
    parents: &mut [Row],
    sources: Option<&[Option<Row>]>,
    loaded: Vec<Row>,
) -> Result<()> {
    let mut by_key = HashMap::new();
    for item in loaded {
        if let Some(key) = match_key(&item, enrichment, None) {
            by_key.entry(key).or_insert(item);
        }
    }
    for (index, parent) in parents.iter_mut().enumerate() {
        let Some(key) = match_key(parent, enrichment, source_at(sources, index)) else {
            continue;
        };
        if let Some(nested) = by_key.get(&key) {
            parent.set_payload(
                &enrichment.destination_property,
                nested.payload(&enrichment.destination_property),
            )?;
            continue;
        }
        if enrichment.r#type == EnrichmentPropertyType::List {
            parent.set_payload(&enrichment.destination_property, Vec::new())?;
        }
    }
    Ok(())
}

fn columns(schema: &Schema) -> Vec<String> {
    let mut names: Vec<String> = schema.columns.keys().cloned().collect();
    names.sort();
    if names.is_empty() {
        vec!["Id".into()]
    } else {
        names
    }
}

fn entity_of<E: Entity>(repo: &dyn IReadonlyRepository<E>) -> String {
    let name = &repo.schema().type_name;
    if name.is_empty() {
        std::any::type_name::<E>()
            .rsplit("::")
            .next()
            .unwrap_or("items")
            .to_string()
    } else {
        name.clone()
    }
}
