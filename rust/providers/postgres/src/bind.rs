use crate::statement_renderer::quote_identifiers;
use datasources::Value;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use tokio_postgres::types::{Kind, Type};

const CACHE_LIMIT: usize = 256;

fn rewrites() -> &'static Mutex<HashMap<String, (String, Vec<String>)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (String, Vec<String>)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn rewrite(sql: &str) -> (String, Vec<String>) {
    if let Ok(cache) = rewrites().lock() {
        if let Some(hit) = cache.get(sql) {
            return hit.clone();
        }
    }
    let quoted = quote_identifiers(sql);
    let mut names = Vec::<String>::new();
    let mut index_of = HashMap::<String, usize>::new();
    let mut out = String::with_capacity(quoted.len());
    let chars: Vec<char> = quoted.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '$'
            && i + 1 < chars.len()
            && (chars[i + 1].is_ascii_alphabetic() || chars[i + 1] == '_')
        {
            i += 1;
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect();
            let index = if let Some(&index) = index_of.get(&name) {
                index
            } else {
                let index = names.len();
                index_of.insert(name.clone(), index);
                names.push(name);
                index
            };
            out.push('$');
            out.push_str(&(index + 1).to_string());
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    let layout = (out, names);
    if let Ok(mut cache) = rewrites().lock() {
        if cache.len() >= CACHE_LIMIT {
            if let Some(key) = cache.keys().next().cloned() {
                cache.remove(&key);
            }
        }
        cache.insert(sql.to_string(), layout.clone());
    }
    layout
}

pub fn to_postgres(sql: &str, params: &HashMap<String, Value>) -> (String, Vec<Value>) {
    let (out, names) = rewrite(sql);
    let values = names
        .iter()
        .map(|name| params.get(name).cloned().unwrap_or(Value::Null))
        .collect();
    (out, values)
}

pub fn param_type(value: &Value) -> Type {
    match value {
        Value::Bool(_) => Type::BOOL,
        Value::Int(_) => unspecified(),
        Value::Float(_) => Type::FLOAT8,
        Value::DateTime(_) => Type::TIMESTAMPTZ,
        Value::Uuid(_) => Type::UUID,
        Value::Decimal(_) => Type::NUMERIC,
        Value::Binary(_) => Type::BYTEA,
        _ => unspecified(),
    }
}

fn unspecified() -> Type {
    Type::new("unspecified".into(), 0, Kind::Simple, "pg_catalog".into())
}

pub fn param_types(values: &[Value]) -> Vec<Type> {
    values.iter().map(param_type).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn reuses_first_seen_placeholder() {
        let sql = "SELECT * FROM t WHERE id = $id AND n = $id";
        let first = to_postgres(sql, &HashMap::from([("id".into(), Value::Int(1))]));
        let second = to_postgres(sql, &HashMap::from([("id".into(), Value::Int(2))]));
        assert_eq!(first.0, "SELECT * FROM t WHERE id = $1 AND n = $1");
        assert_eq!(first.0, second.0);
        assert_eq!(first.1, vec![Value::Int(1)]);
        assert_eq!(second.1, vec![Value::Int(2)]);
    }
}
