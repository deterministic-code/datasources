use datasources::{Casing, DatasourceError, KeywordCasing, Result, StatementNaming};
use generators_common::{create_datasource_naming, DatasourceNaming};
use std::collections::HashMap;

#[derive(Clone)]
pub struct PackCasing {
    naming: DatasourceNaming,
    always_plural: DatasourceNaming,
    pub strategy: StatementNaming,
}

impl PackCasing {
    pub fn of(settings: &HashMap<String, String>) -> Result<Self> {
        let mut always = settings.clone();
        always.insert("datasource.pluralize_datatable_names".into(), "true".into());
        let objects = parse_upper_lower(get(settings, "datasource.casing.objects"), "datasource.casing.objects", "preserve")?;
        let keywords = parse_upper_lower(get(settings, "datasource.casing.keywords"), "datasource.casing.keywords", "upper")?;
        let types = identifier(settings, "datasource.casing.types")?;
        Ok(Self {
            naming: create_datasource_naming(settings).map_err(DatasourceError::message)?,
            always_plural: create_datasource_naming(&always).map_err(DatasourceError::message)?,
            strategy: StatementNaming {
                table_name_casing: types,
                field_name_casing: identifier(settings, "datasource.casing.fields")?,
                constraint_name_casing: types,
                trigger_name_casing: types,
                keyword_casing: if keywords == "lower" { KeywordCasing::Lower } else { KeywordCasing::Upper },
                pluralize_tables: settings.get("datasource.pluralize_datatable_names").map(String::as_str) != Some("false"),
                objects,
            },
        })
    }

    pub fn plural_stem(&self, entity: &str) -> String {
        self.always_plural.physical_stem(entity)
    }

    pub fn routine_name(&self, stem: &str) -> String {
        self.object_ident(stem, &self.naming.table_name(stem))
    }

    fn object_ident(&self, stem: &str, converted: &str) -> String {
        if self.naming.is_verbatim(stem) {
            converted.into()
        } else {
            self.strategy.letter(converted)
        }
    }
}

fn identifier(settings: &HashMap<String, String>, path: &str) -> Result<Casing> {
    let raw = get(settings, path);
    let Some(raw) = raw.filter(|s| !s.is_empty()) else {
        return Ok(Casing::Snake);
    };
    if raw.eq_ignore_ascii_case("auto") {
        return Ok(Casing::Snake);
    }
    match raw.to_ascii_lowercase().as_str() {
        "camel" => Ok(Casing::Camel),
        "pascal" => Ok(Casing::Pascal),
        "snake" => Ok(Casing::Snake),
        "kebab" => Ok(Casing::Kebab),
        _ => Err(DatasourceError::message(format!(
            "{path} must be one of [Camel, Pascal, Snake, Kebab] (got \"{raw}\")."
        ))),
    }
}

fn parse_upper_lower(raw: Option<&str>, path: &str, fallback: &str) -> Result<String> {
    let Some(raw) = raw.filter(|s| !s.is_empty()) else {
        return Ok(fallback.into());
    };
    let parsed = raw.to_ascii_lowercase();
    if parsed == "auto" {
        return Ok(fallback.into());
    }
    if parsed == "upper" || parsed == "lower" {
        Ok(parsed)
    } else {
        Err(DatasourceError::message(format!(
            "{path} must be one of [upper, lower] (got \"{raw}\")."
        )))
    }
}

fn get<'a>(settings: &'a HashMap<String, String>, key: &str) -> Option<&'a str> {
    settings.get(key).map(String::as_str)
}
