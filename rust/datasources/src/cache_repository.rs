use crate::entity::Entity;
use crate::result::Result;
use crate::row::Row;
use crate::statements::{ExpressionEvaluator, IWhere};
use crate::value::Value;
use futures_core::Stream;
use std::pin::Pin;
use std::task::{Context, Poll};

struct CacheRead<T> {
    items: std::vec::IntoIter<Result<T>>,
}

impl<T: Send + Unpin> Stream for CacheRead<T> {
    type Item = Result<T>;

    fn poll_next(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        Poll::Ready(self.get_mut().items.next())
    }
}

/// Rows from `items` that match `clause`. `None` keeps every row.
#[doc(hidden)]
pub fn cache_items<T: Entity>(items: Vec<T>, clause: Option<&dyn IWhere>) -> Result<Vec<T>> {
    let Some(clause) = clause else {
        return Ok(items);
    };
    let mut kept = Vec::new();
    for item in items {
        let row = T::object_converter().reverse_convert(&item)?;
        if matches!(
            ExpressionEvaluator.evaluate_where(clause, &row),
            Value::Bool(true)
        ) {
            kept.push(item);
        }
    }
    Ok(kept)
}

/// Rows from `items` that match `clause`. `None` keeps every row.
#[doc(hidden)]
pub fn cache_rows<T: Entity>(items: Vec<T>, clause: Option<&dyn IWhere>) -> Result<Vec<Row>> {
    cache_items(items, clause)?
        .iter()
        .map(|item| T::object_converter().reverse_convert(item))
        .collect()
}

/// A stream of `items`, or one error when the filter failed.
#[doc(hidden)]
pub fn cache_stream<T: Send + Unpin + 'static>(
    items: Result<Vec<T>>,
) -> Pin<Box<dyn Stream<Item = Result<T>> + Send>> {
    let items = match items {
        Ok(items) => items.into_iter().map(Ok).collect::<Vec<_>>(),
        Err(error) => vec![Err(error)],
    };
    Box::pin(CacheRead {
        items: items.into_iter(),
    })
}
