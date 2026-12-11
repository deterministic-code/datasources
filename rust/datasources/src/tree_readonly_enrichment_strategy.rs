use crate::entity::Entity;
use crate::readonly_enrichment_strategy::ReadonlyEnrichmentStrategy;
use crate::row_source::RowMatch;
use async_trait::async_trait;

pub struct TreeReadonlyEnrichmentStrategy;

#[async_trait]
impl<T: Entity> ReadonlyEnrichmentStrategy<T, T> for TreeReadonlyEnrichmentStrategy {
    fn row_match(&self) -> RowMatch {
        RowMatch::Tree
    }
}
