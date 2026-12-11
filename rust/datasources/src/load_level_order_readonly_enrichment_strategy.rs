use crate::entity::Entity;
use crate::readonly_enrichment_strategy::ReadonlyEnrichmentStrategy;
use crate::row_source::RowMatch;
use async_trait::async_trait;

pub struct LoadLevelOrderReadonlyEnrichmentStrategy {
    batch_size: usize,
}

impl Default for LoadLevelOrderReadonlyEnrichmentStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl LoadLevelOrderReadonlyEnrichmentStrategy {
    pub fn new() -> Self {
        Self { batch_size: 500 }
    }

    pub fn with_batch_size(self, batch_size: usize) -> Self {
        Self {
            batch_size: batch_size.max(1),
        }
    }
}

#[async_trait]
impl<T: Entity, TRelated: Entity> ReadonlyEnrichmentStrategy<T, TRelated>
    for LoadLevelOrderReadonlyEnrichmentStrategy
{
    fn row_match(&self) -> RowMatch {
        RowMatch::Level { batch: self.batch_size }
    }

    fn fill_batch_size(&self) -> usize {
        self.batch_size
    }

    fn linked_batch_size(&self) -> Option<usize> {
        Some(self.batch_size)
    }
}

