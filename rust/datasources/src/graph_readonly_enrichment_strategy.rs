use crate::enrichment_via::EnrichmentVia;
use crate::entity::Entity;
use crate::readonly_enrichment_strategy::ReadonlyEnrichmentStrategy;
use crate::repository::IReadonlyRepository;
use crate::row_source::{RowMatch, ViaRows};
use async_trait::async_trait;
use std::sync::Arc;

pub struct GraphReadonlyEnrichmentStrategy<TLink: Entity> {
    link: Arc<dyn IReadonlyRepository<TLink>>,
}

impl<TLink: Entity> GraphReadonlyEnrichmentStrategy<TLink> {
    pub fn new(link: impl EnrichmentVia<TLink>) -> Self {
        Self {
            link: link.read_via(),
        }
    }
}

#[async_trait]
impl<T: Entity, TRelated: Entity, TLink: Entity> ReadonlyEnrichmentStrategy<T, TRelated>
    for GraphReadonlyEnrichmentStrategy<TLink>
{
    fn row_match(&self) -> RowMatch {
        RowMatch::Graph {
            link: Arc::new(ViaRows {
                via: Arc::clone(&self.link),
            }),
        }
    }
}
