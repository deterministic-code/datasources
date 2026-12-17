/// Forwards `IRepository`, `IReadonlyRepository`, and `ICRUDRepository` to `self.inner`.
#[macro_export]
macro_rules! forward_repository {
    (crud $repo:ident, $entity:ty, $type_name:literal) => {
        $crate::forward_repository!(crud $repo, $entity);
        $crate::bind_generated!(crud $repo, $entity);
    };
    (readonly $repo:ident, $entity:ty, $type_name:literal) => {
        $crate::forward_repository!(readonly $repo, $entity);
        $crate::bind_generated!(readonly $repo, $entity, $type_name);
    };
    (crud $repo:ident, $entity:ty) => {
        impl std::ops::Deref for $repo {
            type Target = $crate::CRUDRepository<$entity>;
            fn deref(&self) -> &Self::Target {
                self.inner.as_ref()
            }
        }

        impl $crate::EnrichmentVia<$entity> for &$repo {
            fn into_repos(
                self,
            ) -> (
                std::sync::Arc<dyn $crate::IReadonlyRepository<$entity>>,
                Option<std::sync::Arc<dyn $crate::ICRUDRepository<$entity>>>,
            ) {
                (
                    std::sync::Arc::new(self.clone()) as std::sync::Arc<dyn $crate::IReadonlyRepository<$entity>>,
                    Some(std::sync::Arc::clone(&self.inner) as std::sync::Arc<dyn $crate::ICRUDRepository<$entity>>),
                )
            }
        }

        impl $crate::IRepository for $repo {
            fn entity_type(&self) -> std::any::TypeId {
                $crate::IRepository::entity_type(self.inner.as_ref())
            }

            fn schema(&self) -> &$crate::Schema {
                $crate::IRepository::schema(self.inner.as_ref())
            }
        }

        #[$crate::async_trait]
        impl $crate::IReadonlyRepository<$entity> for $repo {
            fn to_crud(self: std::sync::Arc<Self>) -> Option<std::sync::Arc<dyn $crate::ICRUDRepository<$entity>>> {
                Some(self)
            }

            async fn read_single(
                &self,
                query: Option<&dyn $crate::Statement>,
                options: Option<&$crate::ReadonlyRepositoryMappingOptions>,
            ) -> $crate::Result<Option<$entity>> {
                self.inner.as_ref().read_single(query, options).await
            }

            fn read<'a>(
                &'a self,
                query: Option<&'a dyn $crate::Statement>,
                options: Option<&'a $crate::ReadonlyRepositoryMappingOptions>,
            ) -> std::pin::Pin<Box<dyn $crate::Stream<Item = $crate::Result<$entity>> + Send + 'a>> {
                $crate::IReadonlyRepository::read(self.inner.as_ref(), query, options)
            }

            async fn read_single_where(
                &self,
                clause: &dyn $crate::IWhere,
                options: Option<&$crate::ReadonlyRepositoryMappingOptions>,
            ) -> $crate::Result<Option<$entity>> {
                self.inner.as_ref().read_single_where(clause, options).await
            }

            fn read_where<'a>(
                &'a self,
                clause: &'a dyn $crate::IWhere,
                options: Option<&'a $crate::ReadonlyRepositoryMappingOptions>,
            ) -> std::pin::Pin<Box<dyn $crate::Stream<Item = $crate::Result<$entity>> + Send + 'a>> {
                $crate::IReadonlyRepository::read_where(self.inner.as_ref(), clause, options)
            }

            fn converted_properties(&self) -> Vec<String> {
                $crate::IReadonlyRepository::converted_properties(self.inner.as_ref())
            }

            async fn read_rows_where(&self, clause: &dyn $crate::IWhere) -> $crate::Result<Vec<$crate::Row>> {
                $crate::IReadonlyRepository::read_rows_where(self.inner.as_ref(), clause).await
            }

            async fn read_all_rows(&self) -> $crate::Result<Vec<$crate::Row>> {
                $crate::IReadonlyRepository::read_all_rows(self.inner.as_ref()).await
            }
        }

        #[$crate::async_trait]
        impl $crate::ICRUDRepository<$entity> for $repo {
            async fn create(&self, item: $entity) -> $crate::Result<$entity> {
                self.inner.create(item).await
            }

            async fn update(
                &self,
                item: $entity,
                by_where: Option<&dyn $crate::IWhere>,
                options: Option<&$crate::CRUDWriteOptions>,
            ) -> $crate::Result<$crate::Response> {
                $crate::ICRUDRepository::update(self.inner.as_ref(), item, by_where, options).await
            }

            async fn delete(
                &self,
                item: $entity,
                by_where: Option<&dyn $crate::IWhere>,
                options: Option<&$crate::CRUDWriteOptions>,
            ) -> $crate::Result<$crate::Response> {
                $crate::ICRUDRepository::delete(self.inner.as_ref(), item, by_where, options).await
            }

            async fn read_single_by_id(&self, id: &dyn $crate::IdKey) -> $crate::Result<Option<$entity>> {
                self.inner.read_single_by_id(id).await
            }

            fn id_names(&self) -> Vec<String> {
                $crate::ICRUDRepository::id_names(self.inner.as_ref())
            }

            fn add_middleware(&self, middleware: std::sync::Arc<dyn $crate::CommandMiddleware>) {
                self.inner.add_middleware(middleware)
            }

            async fn create_row(&self, item: $crate::Row) -> $crate::Result<$crate::Row> {
                $crate::ICRUDRepository::create_row(self.inner.as_ref(), item).await
            }

            async fn update_row(
                &self,
                item: $crate::Row,
                by_where: Option<&dyn $crate::IWhere>,
                options: Option<&$crate::CRUDWriteOptions>,
            ) -> $crate::Result<$crate::Response> {
                $crate::ICRUDRepository::update_row(self.inner.as_ref(), item, by_where, options).await
            }

            async fn delete_row(
                &self,
                item: $crate::Row,
                by_where: Option<&dyn $crate::IWhere>,
                options: Option<&$crate::CRUDWriteOptions>,
            ) -> $crate::Result<$crate::Response> {
                $crate::ICRUDRepository::delete_row(self.inner.as_ref(), item, by_where, options).await
            }
        }

        impl $repo {
            pub async fn update(
                &self,
                item: $entity,
                by_where: Option<&dyn $crate::IWhere>,
            ) -> $crate::Result<$crate::Response> {
                $crate::ICRUDRepository::update(self, item, by_where, None).await
            }

            pub async fn delete(
                &self,
                item: $entity,
                by_where: Option<&dyn $crate::IWhere>,
            ) -> $crate::Result<$crate::Response> {
                $crate::ICRUDRepository::delete(self, item, by_where, None).await
            }
        }
    };
    (readonly $repo:ident, $entity:ty) => {
        impl std::ops::Deref for $repo {
            type Target = $crate::ReadonlyRepository<$entity>;
            fn deref(&self) -> &Self::Target {
                self.inner.as_ref()
            }
        }

        impl $crate::EnrichmentVia<$entity> for &$repo {
            fn into_repos(
                self,
            ) -> (
                std::sync::Arc<dyn $crate::IReadonlyRepository<$entity>>,
                Option<std::sync::Arc<dyn $crate::ICRUDRepository<$entity>>>,
            ) {
                (
                    std::sync::Arc::new(self.clone()) as std::sync::Arc<dyn $crate::IReadonlyRepository<$entity>>,
                    None,
                )
            }
        }

        impl $crate::IRepository for $repo {
            fn entity_type(&self) -> std::any::TypeId {
                $crate::IRepository::entity_type(self.inner.as_ref())
            }

            fn schema(&self) -> &$crate::Schema {
                $crate::IRepository::schema(self.inner.as_ref())
            }
        }

        #[$crate::async_trait]
        impl $crate::IReadonlyRepository<$entity> for $repo {
            fn to_crud(self: std::sync::Arc<Self>) -> Option<std::sync::Arc<dyn $crate::ICRUDRepository<$entity>>> {
                None
            }

            async fn read_single(
                &self,
                query: Option<&dyn $crate::Statement>,
                options: Option<&$crate::ReadonlyRepositoryMappingOptions>,
            ) -> $crate::Result<Option<$entity>> {
                self.inner.as_ref().read_single(query, options).await
            }

            fn read<'a>(
                &'a self,
                query: Option<&'a dyn $crate::Statement>,
                options: Option<&'a $crate::ReadonlyRepositoryMappingOptions>,
            ) -> std::pin::Pin<Box<dyn $crate::Stream<Item = $crate::Result<$entity>> + Send + 'a>> {
                $crate::IReadonlyRepository::read(self.inner.as_ref(), query, options)
            }

            async fn read_single_where(
                &self,
                clause: &dyn $crate::IWhere,
                options: Option<&$crate::ReadonlyRepositoryMappingOptions>,
            ) -> $crate::Result<Option<$entity>> {
                self.inner.as_ref().read_single_where(clause, options).await
            }

            fn read_where<'a>(
                &'a self,
                clause: &'a dyn $crate::IWhere,
                options: Option<&'a $crate::ReadonlyRepositoryMappingOptions>,
            ) -> std::pin::Pin<Box<dyn $crate::Stream<Item = $crate::Result<$entity>> + Send + 'a>> {
                $crate::IReadonlyRepository::read_where(self.inner.as_ref(), clause, options)
            }

            fn converted_properties(&self) -> Vec<String> {
                $crate::IReadonlyRepository::converted_properties(self.inner.as_ref())
            }

            async fn read_rows_where(&self, clause: &dyn $crate::IWhere) -> $crate::Result<Vec<$crate::Row>> {
                $crate::IReadonlyRepository::read_rows_where(self.inner.as_ref(), clause).await
            }

            async fn read_all_rows(&self) -> $crate::Result<Vec<$crate::Row>> {
                $crate::IReadonlyRepository::read_all_rows(self.inner.as_ref()).await
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use crate::value::Value;
    use crate::{CRUDRepository, ICRUDRepository, IReadonlyRepository, ReadonlyRepository, Row};
    use futures_util::TryStreamExt;
    use std::sync::Arc;

    #[derive(Clone)]
    struct ForwardCrud {
        pub(crate) inner: Arc<CRUDRepository<Row>>,
    }

    crate::forward_repository!(crud ForwardCrud, Row);

    #[derive(Clone)]
    struct ForwardRead {
        pub(crate) inner: Arc<ReadonlyRepository<Row>>,
    }

    crate::forward_repository!(readonly ForwardRead, Row);

    fn row(id: i64, name: &str) -> Row {
        let mut row = Row::new();
        row.insert("id".into(), Value::Int(id));
        row.insert("name".into(), Value::Text(name.into()));
        row
    }

    #[tokio::test]
    async fn crud_forwards_read_create_and_to_crud() {
        let repo = ForwardCrud {
            inner: Arc::new(CRUDRepository::<Row>::memory(vec![row(1, "Ada")])),
        };
        let rows = IReadonlyRepository::read(&repo, None, None)
            .try_collect::<Vec<_>>()
            .await
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("name"), Some(&Value::Text("Ada".into())));
        let saved = ICRUDRepository::create(&repo, row(2, "Bea")).await.unwrap();
        assert_eq!(saved.get("name"), Some(&Value::Text("Bea".into())));
        let arc = Arc::new(repo);
        assert!(IReadonlyRepository::to_crud(Arc::clone(&arc)).is_some());
        arc.update(row(2, "Bea"), None).await.unwrap();
        arc.delete(row(1, "Ada"), None).await.unwrap();
    }

    #[tokio::test]
    async fn readonly_forwards_read() {
        let repo = ForwardRead {
            inner: Arc::new(ReadonlyRepository::<Row>::memory(vec![row(1, "Ada")])),
        };
        let rows = IReadonlyRepository::read(&repo, None, None)
            .try_collect::<Vec<_>>()
            .await
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert!(IReadonlyRepository::to_crud(Arc::new(repo)).is_none());
    }
}
