use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub struct PathParts {
    pub owner: String,
    pub last: String,
    pub root: bool,
}

const CACHE_LIMIT: usize = 256;

fn aliases_cache() -> &'static Mutex<HashMap<String, Vec<Option<String>>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<Option<String>>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn alias_key(table: &str, fields: &[String], aliases: &[Option<String>]) -> String {
    let mut key = String::with_capacity(table.len() + fields.len() * 16);
    key.push_str(table);
    key.push('\0');
    for field in fields {
        key.push_str(field);
        key.push('\0');
    }
    key.push('\0');
    for alias in aliases {
        if let Some(name) = alias {
            key.push_str(name);
        }
        key.push('\0');
    }
    key
}

pub fn select_field_aliases(
    table: &str,
    fields: &[String],
    aliases: &[Option<String>],
) -> Vec<Option<String>> {
    let key = alias_key(table, fields, aliases);
    if let Ok(cache) = aliases_cache().lock() {
        if let Some(hit) = cache.get(&key) {
            return hit.clone();
        }
    }
    let mut result: Vec<Option<String>> = vec![None; fields.len()];
    let mut used = std::collections::HashSet::new();
    for (index, alias) in aliases.iter().enumerate().take(fields.len()) {
        if let Some(name) = alias {
            used.insert(name.clone());
            result[index] = Some(name.clone());
        }
    }
    for (index, field) in fields.iter().enumerate() {
        if result[index].is_none() {
            if let Some(path) = path_of(field, table) {
                if path.root {
                    used.insert(path.last.clone());
                    result[index] = Some(path.last);
                }
            }
        }
    }
    for (index, field) in fields.iter().enumerate() {
        if result[index].is_none() {
            if let Some(path) = path_of(field, table) {
                if !path.root {
                    let alias = if used.contains(&path.last) {
                        format!("{}{}", path.owner, path.last)
                    } else {
                        path.last
                    };
                    used.insert(alias.clone());
                    result[index] = Some(alias);
                }
            }
        }
    }
    if let Ok(mut cache) = aliases_cache().lock() {
        if cache.len() >= CACHE_LIMIT {
            if let Some(drop) = cache.keys().next().cloned() {
                cache.remove(&drop);
            }
        }
        cache.insert(key, result.clone());
    }
    result
}

pub fn apply_select_field_alias(field: &str, alias: Option<&str>) -> String {
    match alias {
        Some(name) => format!("{field} AS {name}"),
        None => field.to_string(),
    }
}

pub fn path_of(field: &str, table: &str) -> Option<PathParts> {
    if as_index(field).is_some() || field.contains('(') {
        return None;
    }
    let parts = segments(field);
    if parts.len() < 2 {
        return None;
    }
    Some(PathParts {
        owner: parts[parts.len() - 2].clone(),
        last: parts[parts.len() - 1].clone(),
        root: parts.len() == 2 && parts[0] == table,
    })
}

pub fn function_of(field: &str) -> Option<(&str, &str)> {
    let open = field.find('(')?;
    if open == 0 || !field.ends_with(')') {
        return None;
    }
    Some((field[..open].trim(), field[open + 1..field.len() - 1].trim()))
}

pub fn as_index(field: &str) -> Option<usize> {
    field.to_uppercase().find(" AS ")
}

fn segments_cache() -> &'static Mutex<HashMap<String, Vec<String>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<String>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn segments(name: &str) -> Vec<String> {
    if let Ok(cache) = segments_cache().lock() {
        if let Some(hit) = cache.get(name) {
            return hit.clone();
        }
    }
    let parts: Vec<String> = split(name).into_iter().map(str::to_string).collect();
    if let Ok(mut cache) = segments_cache().lock() {
        if cache.len() >= CACHE_LIMIT {
            if let Some(drop) = cache.keys().next().cloned() {
                cache.remove(&drop);
            }
        }
        cache.insert(name.to_string(), parts.clone());
    }
    parts
}

fn split(name: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut quoted = false;
    let mut start = 0;
    for (index, ch) in name.char_indices() {
        if ch == '"' {
            quoted = !quoted;
        }
        if ch == '.' && !quoted {
            parts.push(&name[start..index]);
            start = index + 1;
        }
    }
    parts.push(&name[start..]);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_equal_aliases() {
        let fields = ["Contact.Id".to_string(), "Address.Id".to_string()];
        let first = select_field_aliases("Contact", &fields, &[]);
        let second = select_field_aliases("Contact", &fields, &[]);
        assert_eq!(first, second);
        assert_eq!(first[0].as_deref(), Some("Id"));
        assert_eq!(first[1].as_deref(), Some("AddressId"));
    }

    #[test]
    fn caches_equal_segments() {
        let first = segments("Contact.FirstName");
        let second = segments("Contact.FirstName");
        assert_eq!(first, second);
        assert_eq!(first, ["Contact", "FirstName"]);
    }
}
