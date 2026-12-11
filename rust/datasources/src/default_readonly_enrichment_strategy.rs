use crate::entity::Entity;
use crate::readonly_enrichment_strategy::{ReadonlyEnrichmentStrategy, DEFAULT_FILL_BATCH_SIZE};
use crate::row_source::RowMatch;
use async_trait::async_trait;

pub struct DefaultReadonlyEnrichmentStrategy;

#[async_trait]
impl<T: Entity, TRelated: Entity> ReadonlyEnrichmentStrategy<T, TRelated>
    for DefaultReadonlyEnrichmentStrategy
{
    fn row_match(&self) -> RowMatch {
        RowMatch::Level {
            batch: DEFAULT_FILL_BATCH_SIZE,
        }
    }
}
