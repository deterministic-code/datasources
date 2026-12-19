use crate::built_repository::BuiltRepository;
use crate::command_middleware::CommandMiddleware;
use crate::connection::Connection;
use crate::crud_repository_builder::{write_statements, CRUDRepositoryBuilder};
use crate::crud_repository_options::CRUDRepositoryOptions;
use crate::crud_write_options::CRUDWriteOptions;
use crate::default_write_enrichment_strategy::DefaultWriteEnrichmentStrategy;
use crate::entity::Entity;
use crate::converters::SchemaObject;
use crate::schema_of::SchemaOf;
use crate::enrichment_via::EnrichmentVia;
use crate::i_repository::IRepository;
use crate::IWhere;
use crate::id_key::IdKey;
use crate::statement::Statement;
use crate::readonly_enrichment_strategy::ReadonlyEnrichmentStrategy;
use crate::readonly_repository::ReadonlyRepository;
use crate::repository::{to_stored, ICRUDRepository, IReadonlyRepository};
use crate::repository_tree::RepositoryTree;
use crate::repository_tree_node::RepositoryTreeNode;
use crate::response::Response;
use crate::result::Result;
use crate::row::Row;
use crate::row_persist::{CreateKind, PersistSpec};
use crate::value::Value;
use crate::row_write::RowWrite;
use crate::stubs::StubRepository;
use crate::write_enrichment_strategy::{WriteEnrichmentStrategy, WriteKind};
use crate::write_mode::WriteMode;
use async_trait::async_trait;
use futures_core::Stream;
use std::any::TypeId;
use std::collections::HashSet;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::pin::Pin;
use std::sync::Arc;

pub struct CRUDRepository<T: Entity = Row> {
    pub(crate) readonly: ReadonlyRepository<T>,
    pub(crate) engine: RowWrite,
    pub(crate) tree: RepositoryTree<T>,
    pub(crate) write: Arc<dyn WriteEnrichmentStrategy<T>>,
    strategy: Option<Arc<dyn WriteEnrichmentStrategy<T>>>,
    entity: PhantomData<T>,
}

pub(crate) fn tree_for<T: Entity>(readonly: &ReadonlyRepository<T>) -> RepositoryTree<T> {
    RepositoryTree::new(RepositoryTreeNode::new(
        Arc::new(StubRepository::new("crud")),
        "",
        readonly.enrichments.clone(),
    ))
}

impl CRUDRepository<Row> {
    pub fn new(connection: Arc<dyn Connection>, options: CRUDRepositoryOptions) -> Result<Self> {
        let write = options.write.clone();
        let mut repo = Self::from_built_options(connection, options, CRUDRepositoryBuilder::parts)?;
        if let Some(write) = write {
            repo = repo.with_write(write);
        }
        Ok(repo)
    }
}

impl<T: SchemaObject> CRUDRepository<T> {
    pub fn new(connection: Arc<dyn Connection>, mut options: CRUDRepositoryOptions) -> Result<Self> {
        if options.schema.columns.is_empty() {
            options.schema = SchemaOf::from::<T>();
        }
        Self::from_built_options(connection, options, CRUDRepositoryBuilder::parts_for::<T>)
    }
}

impl<T: Entity> CRUDRepository<T> {
    fn from_built_options(
        connection: Arc<dyn Connection>,
        options: CRUDRepositoryOptions,
        parts: fn(Arc<dyn Connection>, CRUDRepositoryOptions) -> Result<BuiltRepository<T>>,
    ) -> Result<Self> {
        let create_properties = options.create_properties.clone();
        let update_properties = options.update_properties.clone();
        let require_one_row = options.require_one_row;
        let built = parts(connection, options)?;
        let crud_statements = write_statements(&built.statements);
        Self::from_built(
            built,
            crud_statements,
            create_properties,
            update_properties,
            require_one_row,
        )
    }

    fn from_built(
        built: BuiltRepository<T>,
        crud_statements: crate::crud_repository_statements::CRUDRepositoryStatements,
        create_properties: Option<Vec<String>>,
        update_properties: Option<Vec<String>>,
        require_one_row: bool,
    ) -> Result<Self> {
        let id = if built.ids.is_empty() {
            crate::identity::ids_from_schema(&built.schema)
        } else {
            built.ids.clone()
        };
        let readonly = ReadonlyRepository::from_built(built);
        let tree = tree_for(&readonly);
        Ok(Self {
            engine: RowWrite::new(id, create_properties, update_properties, crud_statements, require_one_row),
            readonly,
            tree,
            write: Arc::new(NoopWrite),
            strategy: None,
            entity: PhantomData,
        })
    }

    #[allow(dead_code)]
    pub(crate) fn memory(items: Vec<Row>) -> Self {
        Self::memory_with(items, None)
    }

    #[allow(dead_code)]
    pub(crate) fn memory_with(items: Vec<Row>, write: Option<Arc<dyn WriteEnrichmentStrategy<T>>>) -> Self {
        let readonly = ReadonlyRepository::memory(items);
        let tree = tree_for(&readonly);
        let mut repo = Self {
            readonly,
            engine: RowWrite::new(
                vec!["id".into()],
                None,
                None,
                crate::crud_repository_statements::CRUDRepositoryStatements::empty(),
                false,
            ),
            tree,
            write: write.clone().unwrap_or_else(|| Arc::new(NoopWrite)),
            strategy: None,
            entity: PhantomData,
        };
        if let Some(write) = write {
            repo = repo.with_write(write);
        }
        repo
    }

    pub fn with_write(mut self, write: Arc<dyn WriteEnrichmentStrategy<T>>) -> Self {
        self.engine.use_transaction = write.use_transaction();
        self.engine.skip_unloaded = write.skip_unloaded();
        match write.write_kind() {
            WriteKind::Tree => self.engine.create_kind = CreateKind::Tree,
            WriteKind::Graph => {
                self.engine.create_kind = CreateKind::Graph;
                if let Some(any) = write.as_write_any() {
                    if let Some(default) = any.downcast_ref::<DefaultWriteEnrichmentStrategy<T>>() {
                        self.engine.graph_link = default.graph_writer();
                    }
                }
            }
            WriteKind::Custom => {
                self.strategy = Some(Arc::clone(&write));
                self.engine.engine_persist = false;
            }
            WriteKind::Shared => {}
        }
        self.write = write;
        self
    }

    pub fn add_enriched<TRelated: Entity>(
        &mut self,
        enrichment: crate::enrichment::Enrichment,
        via: impl EnrichmentVia<TRelated>,
        strategy: Option<Arc<dyn ReadonlyEnrichmentStrategy<T, TRelated>>>,
    ) -> &mut Self {
        let (via, persist) = via.into_repos();
        self.engine.add_persist(PersistSpec::children(
            enrichment.clone(),
            Arc::clone(&via),
            persist.clone(),
            None,
        ));
        crate::readonly_repository::install_direct(&self.readonly, enrichment, via, persist, None, strategy);
        self
    }

    pub fn add_linked<TRelated: Entity, TLink: Entity>(
        &mut self,
        enrichment: crate::enrichment::Enrichment,
        via: impl EnrichmentVia<TRelated>,
        link: Arc<dyn ICRUDRepository<TLink>>,
        strategy: Option<Arc<dyn ReadonlyEnrichmentStrategy<T, TRelated>>>,
    ) -> &mut Self {
        let (via, _) = via.into_repos();
        self.engine.add_persist(PersistSpec::linked(
            enrichment.clone(),
            Arc::clone(&via),
            Arc::clone(&link),
        ));
        crate::readonly_repository::install_linked(&self.readonly, enrichment, via, link, strategy);
        self
    }

    pub fn add_middleware(&self, middleware: Arc<dyn CommandMiddleware>) {
        crate::push_middleware(&self.readonly, middleware);
    }

    pub(crate) fn write_sources(&self) -> HashSet<String> {
        self.engine.write_sources(&self.readonly.read)
    }

    fn row_from(&self, item: &T) -> Result<Row> {
        let mut row = to_stored(item)?;
        for name in self.engine.persist_names() {
            if !item.has(&name) {
                continue;
            }
            let rows = item.payload(&name);
            if rows.is_empty() && !matches!(item.cell(&name), Some(Value::Rows(_))) {
                continue;
            }
            row.set_payload(&name, rows)?;
        }
        Ok(row)
    }

    pub async fn create(&self, item: T) -> Result<T> {
        ICRUDRepository::create(self, item).await
    }

    pub async fn update(&self, item: T, by_where: Option<&dyn IWhere>) -> Result<Response> {
        ICRUDRepository::update(self, item, by_where, None).await
    }

    pub async fn delete(&self, item: T, by_where: Option<&dyn IWhere>) -> Result<Response> {
        ICRUDRepository::delete(self, item, by_where, None).await
    }

    pub async fn read_single_by_id(&self, id: &dyn IdKey) -> Result<Option<T>> {
        ICRUDRepository::read_single_by_id(self, id).await
    }

    async fn into_entity(&self, row: Row) -> Result<T> {
        self.readonly.materialize_row(row).await
    }
}

impl<T: Entity> Deref for CRUDRepository<T> {
    type Target = ReadonlyRepository<T>;

    fn deref(&self) -> &Self::Target {
        &self.readonly
    }
}

impl<T: Entity> DerefMut for CRUDRepository<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.readonly
    }
}

impl<T: Entity> IRepository for CRUDRepository<T> {
    fn entity_type(&self) -> TypeId {
        self.readonly.entity_type()
    }

    fn schema(&self) -> &crate::schema::Schema {
        self.readonly.schema()
    }
}

#[async_trait]
impl<T: Entity> IReadonlyRepository<T> for CRUDRepository<T> {
    fn to_crud(self: Arc<Self>) -> Option<Arc<dyn ICRUDRepository<T>>> {
        Some(self)
    }

    async fn read_single(
        &self,
        query: Option<&dyn Statement>,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<T>> {
        self.readonly.read_single(query, options).await
    }

    fn read<'a>(
        &'a self,
        query: Option<&'a dyn Statement>,
        options: Option<&'a crate::ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<T>> + Send + 'a>> {
        self.readonly.read(query, options)
    }

    async fn read_single_where(
        &self,
        clause: &dyn IWhere,
        options: Option<&crate::ReadonlyRepositoryMappingOptions>,
    ) -> Result<Option<T>> {
        self.readonly.read_single_where(clause, options).await
    }

    fn read_where<'a>(
        &'a self,
        clause: &'a dyn IWhere,
        options: Option<&'a crate::ReadonlyRepositoryMappingOptions>,
    ) -> Pin<Box<dyn Stream<Item = Result<T>> + Send + 'a>> {
        self.readonly.read_where(clause, options)
    }

    async fn read_rows_where(&self, clause: &dyn IWhere) -> Result<Vec<Row>> {
        self.readonly.read_rows_where(clause).await
    }

    async fn read_all_rows(&self) -> Result<Vec<Row>> {
        self.readonly.read_all_rows().await
    }

    fn converted_properties(&self) -> Vec<String> {
        self.readonly.converted_properties()
    }
}

#[async_trait]
impl<T: Entity> ICRUDRepository<T> for CRUDRepository<T> {
    async fn create(&self, item: T) -> Result<T> {
        let mut row = self.row_from(&item)?;
        if let Some(strategy) = &self.strategy {
            let mut boxed = Box::new(item);
            row = self.engine.create(&self.readonly.read, row).await?;
            copy_cells(&row, &mut *boxed, self.engine.ids())?;
            strategy
                .persist(&self.tree, std::slice::from_mut(&mut *boxed), WriteMode::Create)
                .await?;
            return Ok(*boxed);
        }
        let created = self.engine.create(&self.readonly.read, row).await?;
        self.into_entity(created).await
    }

    async fn update(
        &self,
        item: T,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response> {
        let row = self.row_from(&item)?;
        if let Some(strategy) = &self.strategy {
            let mut boxed = Box::new(item);
            let response = self
                .engine
                .update(&self.readonly.read, row, by_where, options)
                .await?;
            strategy
                .persist(&self.tree, std::slice::from_mut(&mut *boxed), WriteMode::Update)
                .await?;
            return Ok(response);
        }
        self.engine
            .update(&self.readonly.read, row, by_where, options)
            .await
    }

    async fn delete(
        &self,
        item: T,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response> {
        let row = self.row_from(&item)?;
        if let Some(strategy) = &self.strategy {
            let mut boxed = Box::new(item);
            strategy
                .persist(&self.tree, std::slice::from_mut(&mut *boxed), WriteMode::Delete)
                .await?;
            return self
                .engine
                .delete(&self.readonly.read, row, by_where, options)
                .await;
        }
        self.engine
            .delete(&self.readonly.read, row, by_where, options)
            .await
    }

    fn id_names(&self) -> Vec<String> {
        self.engine.ids().to_vec()
    }

    fn add_middleware(&self, middleware: Arc<dyn CommandMiddleware>) {
        crate::push_middleware(&self.readonly, middleware);
    }

    async fn read_single_by_id(&self, id: &dyn IdKey) -> Result<Option<T>> {
        match self.engine.read_row_by_id(&self.readonly.read, id).await? {
            Some(row) => Ok(Some(self.into_entity(row).await?)),
            None => Ok(None),
        }
    }

    async fn create_row(&self, item: Row) -> Result<Row> {
        self.engine.create(&self.readonly.read, item).await
    }

    async fn update_row(
        &self,
        item: Row,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response> {
        self.engine
            .update(&self.readonly.read, item, by_where, options)
            .await
    }

    async fn delete_row(
        &self,
        item: Row,
        by_where: Option<&dyn IWhere>,
        options: Option<&CRUDWriteOptions>,
    ) -> Result<Response> {
        self.engine
            .delete(&self.readonly.read, item, by_where, options)
            .await
    }
}

struct NoopWrite;

#[async_trait]
impl<T: Entity> WriteEnrichmentStrategy<T> for NoopWrite {
    async fn persist(
        &self,
        _tree: &RepositoryTree<T>,
        _items: &mut [T],
        _mode: WriteMode,
    ) -> Result<()> {
        Ok(())
    }
}

fn copy_cells<T: Entity>(from: &Row, into: &mut T, names: &[String]) -> Result<()> {
    for name in names {
        if let Some(value) = from.get(name).cloned() {
            into.set_cell(name, value)?;
        }
    }
    Ok(())
}
