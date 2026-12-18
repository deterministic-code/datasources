const DEFAULT_SEPARATOR: &str = "GO";

pub fn split_statements(sql: &str) -> Vec<String> {
    split_statements_with(sql, DEFAULT_SEPARATOR)
}

pub fn split_statements_with(sql: &str, separator: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut lines: Vec<&str> = Vec::new();
    let normalized = sql.replace("\r\n", "\n").replace('\r', "\n");
    for line in normalized.split('\n') {
        if line.trim().eq_ignore_ascii_case(separator) {
            let part = lines.join("\n");
            let trimmed = part.trim();
            if !trimmed.is_empty() {
                parts.push(trimmed.to_string());
            }
            lines.clear();
            continue;
        }
        lines.push(line);
    }
    let tail = lines.join("\n");
    let trimmed = tail.trim();
    if !trimmed.is_empty() {
        parts.push(trimmed.to_string());
    }
    parts
}

const CACHE_LIMIT: usize = 256;

fn parameter_cache() -> &'static std::sync::Mutex<std::collections::HashMap<String, Vec<String>>> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, Vec<String>>>> =
        std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

fn scan_parameters(sql: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let bytes = sql.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let prefix = bytes[i];
        if prefix != b'$' && prefix != b':' && prefix != b'@' {
            i += 1;
            continue;
        }
        let mut end = i + 1;
        while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
            end += 1;
        }
        if end == i + 1 {
            i += 1;
            continue;
        }
        if prefix == b'$' && bytes.get(end) == Some(&b'$') {
            i = end + 1;
            continue;
        }
        let name = sql[i + 1..end].to_string();
        if seen.insert(name.clone()) {
            names.push(name);
        }
        i = end;
    }
    names
}

pub fn statement_parameters(sql: &str) -> Vec<String> {
    if let Ok(cache) = parameter_cache().lock() {
        if let Some(hit) = cache.get(sql) {
            return hit.clone();
        }
    }
    let names = scan_parameters(sql);
    if let Ok(mut cache) = parameter_cache().lock() {
        if cache.len() >= CACHE_LIMIT {
            if let Some(key) = cache.keys().next().cloned() {
                cache.remove(&key);
            }
        }
        cache.insert(sql.to_string(), names.clone());
    }
    names
}

#[cfg(test)]
mod tests {
    use super::{split_statements, split_statements_with, statement_parameters};

    #[test]
    fn splits_on_a_whole_line_separator() {
        assert_eq!(split_statements("SELECT 1"), vec!["SELECT 1"]);
        assert_eq!(
            split_statements("SELECT 1 AS id; SELECT 2 AS id"),
            vec!["SELECT 1 AS id; SELECT 2 AS id"]
        );
        let mysql = "CREATE PROCEDURE add_user()\nBEGIN\n  INSERT INTO t VALUES (1);\nEND";
        assert_eq!(split_statements(mysql), vec![mysql]);
        assert_eq!(
            split_statements("DROP PROCEDURE IF EXISTS bulk_create_user;\nGO\nCREATE PROCEDURE bulk_create_user()\nBEGIN\n  INSERT INTO t VALUES (1);\nEND;"),
            vec![
                "DROP PROCEDURE IF EXISTS bulk_create_user;",
                "CREATE PROCEDURE bulk_create_user()\nBEGIN\n  INSERT INTO t VALUES (1);\nEND;",
            ]
        );
        assert_eq!(
            split_statements("SELECT 'GO' AS id; SELECT 2"),
            vec!["SELECT 'GO' AS id; SELECT 2"]
        );
        assert_eq!(
            split_statements("SELECT 1\nGO\nSELECT 2"),
            vec!["SELECT 1", "SELECT 2"]
        );
        assert_eq!(split_statements("GO\nSELECT 1"), vec!["SELECT 1"]);
        assert_eq!(
            split_statements("SELECT 1;\ngo\nSELECT 2"),
            vec!["SELECT 1;", "SELECT 2"]
        );
        assert_eq!(split_statements("SELECT 1;\nGO \t"), vec!["SELECT 1;"]);
        assert_eq!(
            split_statements("SELECT 1;\nG"),
            vec!["SELECT 1;\nG"]
        );
        assert_eq!(
            split_statements("SELECT 1;\nGOING"),
            vec!["SELECT 1;\nGOING"]
        );
        assert_eq!(
            split_statements("SELECT 1;\nGO SELECT 2"),
            vec!["SELECT 1;\nGO SELECT 2"]
        );
        assert_eq!(
            split_statements_with("SELECT 1\nBATCH\nSELECT 2", "BATCH"),
            vec!["SELECT 1", "SELECT 2"]
        );
    }

    #[test]
    fn parameter_token_uses_a_word_boundary() {
        assert_eq!(
            statement_parameters("INSERT INTO t (a, b) VALUES ($a__0, $b__0), ($a__1, $b__1)"),
            vec!["a__0", "b__0", "a__1", "b__1"]
        );
    }
}
