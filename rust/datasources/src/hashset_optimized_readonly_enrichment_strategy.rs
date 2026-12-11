use crate::entity::Entity;
use crate::readonly_enrichment_strategy::{ReadonlyEnrichmentStrategy, DEFAULT_FILL_BATCH_SIZE};
use crate::row_source::RowMatch;
use async_trait::async_trait;

pub struct HashsetOptimizedReadonlyEnrichmentStrategy;

#[async_trait]
impl<T: Entity, TRelated: Entity> ReadonlyEnrichmentStrategy<T, TRelated>
    for HashsetOptimizedReadonlyEnrichmentStrategy
{
    fn row_match(&self) -> RowMatch {
        RowMatch::HashSet {
            batch: DEFAULT_FILL_BATCH_SIZE,
        }
    }
}
