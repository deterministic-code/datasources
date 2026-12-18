use crate::value::Value;
use std::ops::{Index, IndexMut};
use std::sync::Arc;

#[derive(Clone, Debug, Default)]
pub struct Row {
    names: Arc<Vec<String>>,
    cells: Arc<Vec<Value>>,
}

impl Row {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            names: Arc::new(Vec::with_capacity(capacity)),
            cells: Arc::new(Vec::with_capacity(capacity)),
        }
    }

    pub fn from_shared_names(names: Arc<Vec<String>>, cells: Vec<Value>) -> Self {
        debug_assert_eq!(names.len(), cells.len());
        Self {
            names,
            cells: Arc::new(cells),
        }
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    pub fn get(&self, name: impl AsRef<str>) -> Option<&Value> {
        self.index_of(name.as_ref()).map(|index| &self.cells[index])
    }

    pub fn get_mut(&mut self, name: impl AsRef<str>) -> Option<&mut Value> {
        let index = self.index_of(name.as_ref())?;
        Some(&mut Arc::make_mut(&mut self.cells)[index])
    }

    pub fn contains_key(&self, name: impl AsRef<str>) -> bool {
        self.index_of(name.as_ref()).is_some()
    }

    pub fn insert(&mut self, name: String, value: Value) -> Option<Value> {
        if let Some(index) = self.index_of(&name) {
            return Some(std::mem::replace(
                &mut Arc::make_mut(&mut self.cells)[index],
                value,
            ));
        }
        Arc::make_mut(&mut self.names).push(name);
        Arc::make_mut(&mut self.cells).push(value);
        None
    }

    pub fn remove(&mut self, name: impl AsRef<str>) -> Option<Value> {
        let index = self.index_of(name.as_ref())?;
        Arc::make_mut(&mut self.names).remove(index);
        Some(Arc::make_mut(&mut self.cells).remove(index))
    }

    pub fn clear(&mut self) {
        Arc::make_mut(&mut self.names).clear();
        Arc::make_mut(&mut self.cells).clear();
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.names.iter()
    }

    pub fn values(&self) -> impl Iterator<Item = &Value> {
        self.cells.iter()
    }

    pub fn into_values(self) -> std::vec::IntoIter<Value> {
        match Arc::try_unwrap(self.cells) {
            Ok(cells) => cells.into_iter(),
            Err(cells) => (*cells).clone().into_iter(),
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &Value)> {
        self.names.iter().zip(self.cells.iter())
    }

    pub fn iter_mut(
        &mut self,
    ) -> std::iter::Zip<std::slice::Iter<'_, String>, std::slice::IterMut<'_, Value>> {
        let Row { names, cells } = self;
        names.iter().zip(Arc::make_mut(cells).iter_mut())
    }

    pub(crate) fn set(&mut self, name: &str, value: Value) {
        if let Some(cell) = self.get_mut(name) {
            *cell = value;
            return;
        }
        self.insert(name.to_string(), value);
    }

    fn index_of(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|found| found == name)
    }
}

impl PartialEq for Row {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len()
            && self
                .iter()
                .all(|(name, value)| other.get(name) == Some(value))
    }
}

impl Eq for Row {}

impl Index<&str> for Row {
    type Output = Value;

    fn index(&self, name: &str) -> &Self::Output {
        self.get(name)
            .unwrap_or_else(|| panic!("no entry found for key {name:?}"))
    }
}

impl IndexMut<&str> for Row {
    fn index_mut(&mut self, name: &str) -> &mut Self::Output {
        if self.get(name).is_none() {
            panic!("no entry found for key {name:?}");
        }
        self.get_mut(name).expect("row")
    }
}

impl IntoIterator for Row {
    type Item = (String, Value);
    type IntoIter = std::iter::Zip<std::vec::IntoIter<String>, std::vec::IntoIter<Value>>;

    fn into_iter(self) -> Self::IntoIter {
        let names = match Arc::try_unwrap(self.names) {
            Ok(names) => names,
            Err(names) => (*names).clone(),
        };
        let cells = match Arc::try_unwrap(self.cells) {
            Ok(cells) => cells,
            Err(cells) => (*cells).clone(),
        };
        names.into_iter().zip(cells)
    }
}

impl<'a> IntoIterator for &'a Row {
    type Item = (&'a String, &'a Value);
    type IntoIter = std::iter::Zip<std::slice::Iter<'a, String>, std::slice::Iter<'a, Value>>;

    fn into_iter(self) -> Self::IntoIter {
        self.names.iter().zip(self.cells.iter())
    }
}

impl Extend<(String, Value)> for Row {
    fn extend<T: IntoIterator<Item = (String, Value)>>(&mut self, iter: T) {
        for (name, value) in iter {
            self.insert(name, value);
        }
    }
}

impl FromIterator<(String, Value)> for Row {
    fn from_iter<T: IntoIterator<Item = (String, Value)>>(iter: T) -> Self {
        let iter = iter.into_iter();
        let (lower, _) = iter.size_hint();
        let mut row = Self::with_capacity(lower);
        row.extend(iter);
        row
    }
}

impl<const N: usize> From<[(String, Value); N]> for Row {
    fn from(pairs: [(String, Value); N]) -> Self {
        pairs.into_iter().collect()
    }
}

impl From<Vec<(String, Value)>> for Row {
    fn from(pairs: Vec<(String, Value)>) -> Self {
        pairs.into_iter().collect()
    }
}

impl From<std::collections::HashMap<String, Value>> for Row {
    fn from(map: std::collections::HashMap<String, Value>) -> Self {
        map.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clone_shares_until_insert() {
        let mut left = Row::from([("id".into(), Value::Int(1))]);
        let right = left.clone();
        left.insert("id".into(), Value::Int(2));
        assert_eq!(right.get("id"), Some(&Value::Int(1)));
        assert_eq!(left.get("id"), Some(&Value::Int(2)));
    }

    #[test]
    fn equal_ignores_order() {
        let left = Row::from([("a".into(), Value::Int(1)), ("b".into(), Value::Int(2))]);
        let right = Row::from([("b".into(), Value::Int(2)), ("a".into(), Value::Int(1))]);
        assert_eq!(left, right);
    }
}
