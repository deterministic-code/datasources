use crate::built_repository::BuiltRepository;
use crate::command::Command;
use crate::command_middleware::CommandMiddleware;
use crate::connection::Connection;
use crate::enrichment_via::EnrichmentVia;
use crate::converters::{SchemaObject, TypeConverter};
use crate::entity::Entity;
use crate::i_repository::IRepository;
use crate::schema_of::SchemaOf;
use crate::parameter::Parameter;
use crate::readonly_enrichment_strategy::{ReadonlyEnrichmentStrategy, DEFAULT_FILL_BATCH_SIZE};
use crate::readonly_repository_builder::ReadonlyRepositoryBuilder;
use crate::readonly_repository_mapping_options::ReadonlyRepositoryMappingOptions;
use crate::repository::{map_stream, IReadonlyRepository};
use crate::result::Result;
use crate::row::Row;
use crate::row_children::ChildSpec;
use crate::row_read::RowRead;
pub(crate) use crate::row_read::ReadQuery;
use crate::row_source::{RowMatch, ViaRows};
use crate::schema::Schema;
use crate::statement::Statement;
use crate::stored_enrichment::StoredEnrichment;
use crate::IWhere;
use async_trait::async_trait;
use futures_core::Stream;
use futures_util::stream::try_unfold;
use futures_util::TryStreamExt;
use std::any::TypeId;
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::Arc;

pub struct ReadonlyRepository<T: Entity = Row> {
    pub(crate) read: RowRead<T>,
    pub(crate) entity_type: TypeId,
    pub(crate) enrichments: Arc<std::sync::Mutex<Vec<StoredEnrichment<T>>>>,
    entity: PhantomData<T>,
}

impl ReadonlyRepository<Row> {
    pub fn new(
        connection: Arc<dyn Connection>,
        options: ReadonlyRepositoryMappingOptions,
    ) -> Result<Self> {
        Ok(Self::from_built(ReadonlyRepositoryBuilder::parts(
            connection, options,
        )?))
    }
}

impl<T: SchemaObject> ReadonlyRepository<T> {
    pub fn new(
        connection: Arc<dyn Connection>,
        mut options: ReadonlyRepositoryMappingOptions,
    ) -> Result<Self> {
        if options.schema.columns.is_empty() {
            options.schema = SchemaOf::from::<T>();
        }
        Ok(Self::from_built(crate::readonly_repository_builder::assemble_entity(
            connection, options, Vec::new(),
        )?))
    }
}

impl<T: Entity> ReadonlyRepository<T> {
    pub fn schema(&self) -> &Schema {
        &self.read.schema
    }

    pub fn from_built(built: BuiltRepository<T>) -> Self {
        Self {
            read: RowRead::from_built(built),
            entity_type: TypeId::of::<T>(),
            enrichments: Arc::new(std::sync::Mutex::new(Vec::new())),
            entity: PhantomData,
        }
    }

    #[allow(dead_code)]
    pub(crate) fn memory(items: Vec<Row>) -> Self {
        Self {
            read: RowRead::memory(items),
            entity_type: TypeId::of::<T>(),
            enrichments: Arc::new(std::sync::Mutex::new(Vec::new())),
            entity: PhantomData,
        }
    }

    pub fn add_enriched<TRelated: Entity>(
        &mut self,
        enrichment: crate::enrichment::Enrichment,
        via: impl EnrichmentVia<TRelated>,
        strategy: Option<Arc<dyn ReadonlyEnrichmentStrategy<T, TRelated>>>,
    ) -> &mut Self {
        install_direct(self, enrichment, via.read_via(), None, None, strategy);
        self
    }

    pub fn add_middleware(&mut self, middleware: Arc<dyn CommandMiddleware>) {
        push_middleware(self, middleware);
    }

    fn enriched_with(&self, options: Option<&ReadonlyRepositoryMappingOptions>) -> bool {
        if options.and_then(|opts| opts.enrichment.as_ref()).is_some() {
            return true;
        }
        let entries = self.enrichments.lock().expect("enrichments");
        let enrich = options.and_then(|opts| opts.enrich.as_ref());
        entries.iter().any(|entry| entry.selected(enrich))
    }

    pub(crate) fn command(&self) -> Arc<dyn Command> {
        self.read.command()
    }

    pub(crate) async fn fill_selected(
        &self,
        parents: &mut Vec<T>,
        sources: Option<&[Option<Row>]>,
        selection: Option<&crate::enrichment_selection::EnrichmentSelection>,
    ) -> Result<()> {
        let entries = self.enrichments.lock().expect("enrichments").clone();
        for entry in entries {
            entry.apply_selected(parents, sources, selection).await?;
        }
        Ok(())
    }

    pub async fn read_single(
        &self,
        query: Option<&dyn Statement>,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<T>> {
        IReadonlyRepository::read_single(self, query, options).await
    }

    pub fn read<'a>(
        &'a self,
        query: Option<&'a dyn Statement>,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<T>> + Send + 'a>> {
        IReadonlyRepository::read(self, query, options)
    }

    pub async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<T>> {
        IReadonlyRepository::read_single_where(self, clause, options).await
    }

    pub fn read_where<'a>(
        &'a self,
        clause: &'a dyn IWhere,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<T>> + Send + 'a>> {
        IReadonlyRepository::read_where(self, clause, options)
    }
}

impl<T: Entity> IRepository for ReadonlyRepository<T> {
    fn entity_type(&self) -> TypeId {
        self.entity_type
    }

    fn schema(&self) -> &Schema {
        ReadonlyRepository::schema(self)
    }
}

impl<T: Entity> ReadonlyRepository<T> {
    pub(crate) fn read_rows<'a>(
        &'a self,
        query: ReadQuery<'a>,
        parameters: Option<&'a [Parameter]>,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<Row>> + Send + 'a>> {
        self.read.read_rows(query, parameters, options, self.enriched_with(options))
    }

    pub(crate) async fn rows_where(&self, clause: &dyn IWhere) -> Result<Vec<Row>> {
        self.matched(ReadQuery::clause(clause), None).await
    }

    pub(crate) async fn rows_all(&self) -> Result<Vec<Row>> {
        self.matched(ReadQuery::All, None).await
    }

    async fn matched(
        &self,
        query: ReadQuery<'_>,
        selection: Option<&crate::enrichment_selection::EnrichmentSelection>,
    ) -> Result<Vec<Row>> {
        let pairs = self.read.read_tracked(query, None, None).await?;
        if !self.read.has_children() {
            return Ok(pairs.into_iter().map(|(row, _)| row).collect());
        }
        let (parents, sources): (Vec<Row>, Vec<Option<Row>>) = pairs.into_iter().unzip();
        self.read.match_tracked(parents, &sources, selection).await
    }
}

#[async_trait]
impl<T: Entity> IReadonlyRepository<T> for ReadonlyRepository<T> {
    async fn read_single(
        &self,
        query: Option<&dyn Statement>,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<T>> {
        self.read(query, options).try_next().await
    }

    fn read<'a>(
        &'a self,
        query: Option<&'a dyn Statement>,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<T>> + Send + 'a>> {
        self.read_query(ReadQuery::statement(query), options)
    }

    async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<T>> {
        self.read_where(clause, options).try_next().await
    }

    fn read_where<'a>(
        &'a self,
        clause: &'a dyn IWhere,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<T>> + Send + 'a>> {
        self.read_query(ReadQuery::clause(clause), options)
    }

    async fn read_rows_where(&self, clause: &dyn IWhere) -> Result<Vec<Row>> {
        let mut rows = self.rows_where(clause).await?;
        if self.has_custom() {
            rows = self.custom_rows(rows, None).await?;
        }
        Ok(rows)
    }

    async fn read_all_rows(&self) -> Result<Vec<Row>> {
        let mut rows = self.rows_all().await?;
        if self.has_custom() {
            rows = self.custom_rows(rows, None).await?;
        }
        Ok(rows)
    }

    fn converted_properties(&self) -> Vec<String> {
        self.read
            .row_converter
            .as_ref()
            .map(|converter| converter.fields.keys().cloned().collect())
            .unwrap_or_default()
    }
}

impl<T: Entity> ReadonlyRepository<T> {
    fn read_query<'a>(
        &'a self,
        query: ReadQuery<'a>,
        options: Option<&'a ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<T>> + Send + 'a>> {
        if !self.enriched_with(options) {
            return map_stream(
                self.read_rows(query, None, options),
                self.read.object_converter.as_ref(),
            );
        }
        Box::pin(try_unfold(None, move |state| async move {
            match state {
                None => {
                    let pairs = self.read.read_tracked(query, None, options).await?;
                    next_entities(self.entities_from(pairs, options).await?)
                }
                Some(items) => next_entities_iter(items),
            }
        }))
    }

    async fn entities_from(
        &self,
        pairs: Vec<(Row, Option<Row>)>,
        options: Option<&ReadonlyRepositoryMappingOptions>,
    ) -> Result<Vec<T>> {
        let (mut rows, sources): (Vec<Row>, Vec<Option<Row>>) = pairs.into_iter().unzip();
        if let Some(strategy) = options.and_then(|opts| opts.enrichment.clone()) {
            let via = Arc::new(ReadonlyRepository::<Row>::memory(Vec::new()));
            strategy
                .apply(
                    via,
                    &crate::Enrichment::new("", "", "", None, crate::EnrichmentPropertyType::Object),
                    &mut rows,
                    Some(&sources),
                )
                .await?;
            return rows
                .into_iter()
                .map(|row| nested_item(self.read.object_converter.as_ref(), row))
                .collect();
        }
        let selection = options.and_then(|opts| opts.enrich.as_ref());
        let names = self.read.payload_names(selection);
        let rows = self.read.match_tracked(rows, &sources, selection).await?;
        let mut items = attach_all(self.read.object_converter.as_ref(), &rows, &names)?;
        self.fill_selected(&mut items, Some(&sources), selection).await?;
        Ok(items)
    }

    pub(crate) async fn materialize_row(&self, row: Row) -> Result<T> {
        let source = row.clone();
        let items = self.entities_from(vec![(row, Some(source))], None).await?;
        Ok(items.into_iter().next().expect("mapped row"))
    }

    fn has_custom(&self) -> bool {
        self.enrichments
            .lock()
            .expect("enrichments")
            .iter()
            .any(|entry| !entry.shared)
    }

    async fn custom_rows(
        &self,
        rows: Vec<Row>,
        selection: Option<&crate::enrichment_selection::EnrichmentSelection>,
    ) -> Result<Vec<Row>> {
        let names = self.read.payload_names(selection);
        let mut items = attach_all(self.read.object_converter.as_ref(), &rows, &names)?;
        self.fill_selected(&mut items, None, selection).await?;
        items
            .iter()
            .map(|item| self.read.reverse_convert(item))
            .collect()
    }
}

fn next_entities<T>(items: Vec<T>) -> Result<Option<(T, Option<std::vec::IntoIter<T>>)>> {
    next_entities_iter(items.into_iter())
}

fn next_entities_iter<T>(
    mut items: std::vec::IntoIter<T>,
) -> Result<Option<(T, Option<std::vec::IntoIter<T>>)>> {
    Ok(items.next().map(|item| (item, Some(items))))
}

fn nested_item<T: Entity>(converter: &dyn TypeConverter<T, Row>, row: Row) -> Result<T> {
    let mut item = converter.convert(&row)?;
    item.hydrate_from_row(&row)?;
    Ok(item)
}

fn attach_all<T: Entity>(
    converter: &dyn TypeConverter<T, Row>,
    rows: &[Row],
    names: &[String],
) -> Result<Vec<T>> {
    rows.iter().map(|row| attach(converter, row, names)).collect()
}

fn attach<T: Entity>(
    converter: &dyn TypeConverter<T, Row>,
    row: &Row,
    names: &[String],
) -> Result<T> {
    let mut item = converter.convert(row)?;
    for name in names {
        item.set_payload(name, row.payload(name))?;
    }
    Ok(item)
}

pub(crate) fn push_middleware<T: Entity>(repo: &ReadonlyRepository<T>, middleware: Arc<dyn CommandMiddleware>) {
    repo.read.push_middleware(middleware);
}

pub(crate) fn install_direct<T: Entity, TRelated: Entity>(
    repo: &ReadonlyRepository<T>,
    enrichment: crate::enrichment::Enrichment,
    via: Arc<dyn IReadonlyRepository<TRelated>>,
    persist: Option<Arc<dyn crate::ICRUDRepository<TRelated>>>,
    persist_bulk: Option<Arc<crate::BulkCRUDRepository>>,
    strategy: Option<Arc<dyn ReadonlyEnrichmentStrategy<T, TRelated>>>,
) {
    let shared = match &strategy {
        None => Some(ChildSpec::from_match(
            enrichment.clone(),
            Arc::new(ViaRows { via: Arc::clone(&via) }),
            RowMatch::Level { batch: DEFAULT_FILL_BATCH_SIZE },
        )),
        Some(strategy) => match strategy.row_match() {
            RowMatch::Custom => None,
            kind => Some(ChildSpec::from_match(
                enrichment.clone(),
                Arc::new(ViaRows { via: Arc::clone(&via) }),
                kind,
            )),
        },
    };
    let stored = match shared {
        Some(spec) => {
            repo.read.add_child(spec);
            StoredEnrichment::shared_direct(enrichment, via, persist, persist_bulk)
        }
        None => StoredEnrichment::direct_bulk(
            enrichment,
            via,
            persist,
            persist_bulk,
            strategy.expect("custom enrichment"),
        ),
    };
    repo.enrichments.lock().expect("enrichments").push(stored);
}

pub(crate) fn install_linked<T: Entity, TRelated: Entity, TLink: Entity>(
    repo: &ReadonlyRepository<T>,
    enrichment: crate::enrichment::Enrichment,
    via: Arc<dyn IReadonlyRepository<TRelated>>,
    link: Arc<dyn crate::ICRUDRepository<TLink>>,
    strategy: Option<Arc<dyn ReadonlyEnrichmentStrategy<T, TRelated>>>,
) {
    let batch = strategy
        .as_ref()
        .and_then(|item| item.linked_batch_size())
        .unwrap_or(DEFAULT_FILL_BATCH_SIZE);
    repo.read.add_child(ChildSpec::linked(
        enrichment.clone(),
        Arc::new(ViaRows { via: Arc::clone(&via) }),
        Arc::new(ViaRows {
            via: crate::repository::as_readonly(Arc::clone(&link)),
        }),
        batch,
    ));
    repo.enrichments
        .lock()
        .expect("enrichments")
        .push(StoredEnrichment::shared_linked(enrichment, via, link));
}
