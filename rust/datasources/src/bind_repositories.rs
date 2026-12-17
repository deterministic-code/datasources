use crate::connection::Connection;
use crate::entity::Entity;
use crate::repository::ICRUDRepository;
use crate::repository_factory::RepositoryFactory;
use crate::result::Result;
use std::sync::Arc;

/// Generated wrapper that `RepositoryFactory::register_generated` can bind.
pub trait BindRepository: Sized + Send + Sync + 'static {
    type Entity: Entity;
    fn open(connection: Arc<dyn Connection>) -> Result<Self>;
    fn open_readonly(
        connection: Arc<dyn Connection>,
    ) -> Result<Arc<dyn crate::IReadonlyRepository<Self::Entity>>>;
    fn as_crud(self: Arc<Self>) -> Result<Arc<dyn ICRUDRepository<Self::Entity>>>;
}

impl RepositoryFactory {
    pub fn register_generated<R: BindRepository>(&self, type_name: &str, plural: &str) {
        self.register_named::<R::Entity>(
            type_name,
            plural,
            |connection| R::open(connection).and_then(|repo| Arc::new(repo).as_crud()),
            |connection| R::open_readonly(connection).expect("repository"),
        );
    }
}

#[macro_export]
macro_rules! bind_generated {
    (crud $repo:ident, $entity:ty) => {
        impl $crate::BindRepository for $repo {
            type Entity = $entity;

            fn open(connection: std::sync::Arc<dyn $crate::Connection>) -> $crate::Result<Self> {
                Self::new(connection)
            }

            fn open_readonly(
                connection: std::sync::Arc<dyn $crate::Connection>,
            ) -> $crate::Result<std::sync::Arc<dyn $crate::IReadonlyRepository<Self::Entity>>> {
                Ok(std::sync::Arc::new(Self::create_readonly(connection)?)
                    as std::sync::Arc<dyn $crate::IReadonlyRepository<Self::Entity>>)
            }

            fn as_crud(
                self: std::sync::Arc<Self>,
            ) -> $crate::Result<std::sync::Arc<dyn $crate::ICRUDRepository<Self::Entity>>> {
                Ok(self)
            }
        }
    };
    (readonly $repo:ident, $entity:ty, $type_name:literal) => {
        impl $crate::BindRepository for $repo {
            type Entity = $entity;

            fn open(connection: std::sync::Arc<dyn $crate::Connection>) -> $crate::Result<Self> {
                Self::new(connection)
            }

            fn open_readonly(
                connection: std::sync::Arc<dyn $crate::Connection>,
            ) -> $crate::Result<std::sync::Arc<dyn $crate::IReadonlyRepository<Self::Entity>>> {
                Ok(std::sync::Arc::new(Self::create_readonly(connection)?)
                    as std::sync::Arc<dyn $crate::IReadonlyRepository<Self::Entity>>)
            }

            fn as_crud(
                self: std::sync::Arc<Self>,
            ) -> $crate::Result<std::sync::Arc<dyn $crate::ICRUDRepository<Self::Entity>>> {
                Err($crate::DatasourceError::message(concat!(
                    $type_name,
                    " is a readonly lookup"
                )))
            }
        }
    };
}

#[macro_export]
macro_rules! repository_getter {
    ($plural:ident, $module:ident :: $class:ident) => {
        fn $plural(&self) -> std::sync::Arc<super::$module::$class> {
            std::sync::Arc::new(
                super::$module::$class::new(self.bind_connection(None)).expect(stringify!($plural)),
            )
        }
    };
}

#[macro_export]
macro_rules! bind_repositories {
    ($register:expr) => {
        #[$crate::ctor(crate_path = $crate)]
        fn __datasources_bind_repositories() {
            $crate::RepositoryFactory::bind($register);
        }
    };
}
