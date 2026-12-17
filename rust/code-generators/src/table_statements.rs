use crate::schema::{
    field_overlay, field_stem, overlay_of, resolve_reference, table_identity, table_stem,
    uses_generated_id_column, SqlTable,
};
use crate::spec::{is_pk_field, SpecTypeField};
use datasources::{
    Column, ColumnDefault, CreateIndexStatement, CreateTableStatement, CreateTriggerStatement,
    DropIndexStatement, DropRoutineStatement, DropTableStatement, DropTriggerStatement, ForeignKey,
    ForeignKeyStatement, NotNull, PrimaryKey, Result, StatementNaming, TableConstraint, UniqueConstraint,
};

fn column_name(naming: &StatementNaming, table: &SqlTable, logical: &str) -> String {
    CreateTableStatement::column_name(&field_stem(table, logical), naming)
}

pub fn create_table(table: &SqlTable, naming: &StatementNaming, tables: &[SqlTable]) -> Result<CreateTableStatement> {
    let keys = table_identity(table);
    let columns: Vec<Column> = table
        .fields
        .iter()
        .map(|field| column_of(naming, table, field))
        .collect::<Result<_>>()?;
    let uniques: Vec<TableConstraint> = table
        .fields
        .iter()
        .filter(|field| field_overlay(table, &field.name).and_then(|o| o.is_unique) == Some(true) || field.name == "uuid")
        .map(|field| {
            let name = UniqueConstraint::name_of(&table_stem(table), naming, &[&field_stem(table, &field.name), "unique_constraint"]);
            let col = column_name(naming, table, &field.name);
            UniqueConstraint::new(name, &[col.as_str()])
        })
        .collect();
    let foreign_keys: Vec<TableConstraint> = table
        .fields
        .iter()
        .filter(|field| field.references.is_some() || field.reference_pair.is_some())
        .map(|field| foreign_key_of(naming, tables, table, field))
        .collect::<Result<_>>()?;
    let overlay = overlay_of(table);
    let pk: Vec<TableConstraint> = if keys.len() > 1 {
        let cols: Vec<String> = keys.iter().map(|key| column_name(naming, table, key)).collect();
        let refs: Vec<&str> = cols.iter().map(String::as_str).collect();
        vec![PrimaryKey::new(PrimaryKey::name_of(&table_stem(table), naming, &["primary_key"]), &refs)]
    } else if keys.len() == 1
        && table
            .fields
            .iter()
            .any(|field| is_pk_field(field, &table.as_type(), Some(&overlay)))
    {
        let col = column_name(naming, table, &keys[0]);
        vec![PrimaryKey::new(
            PrimaryKey::name_of(&table_stem(table), naming, &["primary_key"]),
            &[col.as_str()],
        )]
    } else {
        vec![]
    };
    let mut constraints = pk;
    constraints.extend(uniques);
    constraints.extend(foreign_keys);
    Ok(CreateTableStatement::new(table.table_name.clone(), &columns, &constraints))
}

pub fn create_index(
    naming: &StatementNaming,
    table: &SqlTable,
    index: &crate::spec::DatasourceIndex,
) -> CreateIndexStatement {
    let cols: Vec<String> = index
        .fields
        .iter()
        .map(|column| column_name(naming, table, column))
        .collect();
    let refs: Vec<&str> = cols.iter().map(String::as_str).collect();
    CreateIndexStatement::new(
        CreateIndexStatement::name_of(&table_stem(table), naming, &[&index.name, "index"]),
        table.table_name.clone(),
        &refs,
        index.is_unique,
    )
}

pub fn drop_table(table: &str) -> DropTableStatement {
    DropTableStatement::new(table)
}

pub fn drop_index(name: &str, table: &str) -> DropIndexStatement {
    DropIndexStatement::new(name, table)
}

pub fn drop_trigger(name: &str, table: &str) -> DropTriggerStatement {
    DropTriggerStatement::new(name, table)
}

pub fn column(naming: &StatementNaming, table: &SqlTable, field: &SpecTypeField) -> Result<Column> {
    column_of(naming, table, field)
}

pub fn unique_of(naming: &StatementNaming, table: &SqlTable, field: &SpecTypeField) -> TableConstraint {
    let name = UniqueConstraint::name_of(&table_stem(table), naming, &[&field_stem(table, &field.name), "unique_constraint"]);
    let col = column_name(naming, table, &field.name);
    UniqueConstraint::new(name, &[col.as_str()])
}

pub fn foreign_key_of(naming: &StatementNaming, tables: &[SqlTable], table: &SqlTable, field: &SpecTypeField) -> Result<TableConstraint> {
    let reference = resolve_reference(tables, naming, field)?;
    let name = ForeignKey::name_of(&table_stem(table), naming, &[&field_stem(table, &field.name), "foreign_key"]);
    let col = column_name(naming, table, &field.name);
    Ok(ForeignKey::new(
        name,
        &[col.as_str()],
        reference.0,
        &[reference.1.as_str()],
        None,
        None,
    ))
}

pub fn add_foreign_key(naming: &StatementNaming, tables: &[SqlTable], table: &SqlTable, field: &SpecTypeField) -> Result<ForeignKeyStatement> {
    let TableConstraint::ForeignKey(fk) = foreign_key_of(naming, tables, table, field)? else {
        return Err(datasources::DatasourceError::message("expected foreign key"));
    };
    Ok(ForeignKeyStatement::new(
        table.table_name.clone(),
        fk.name,
        fk.columns,
        fk.references_table,
        fk.references_columns,
        "add",
    )
    .with_create(create_table(table, naming, tables)?))
}

pub fn drop_foreign_key(naming: &StatementNaming, tables: &[SqlTable], table: &SqlTable, field: &SpecTypeField) -> Result<ForeignKeyStatement> {
    let TableConstraint::ForeignKey(fk) = foreign_key_of(naming, tables, table, field)? else {
        return Err(datasources::DatasourceError::message("expected foreign key"));
    };
    Ok(ForeignKeyStatement::new(
        table.table_name.clone(),
        fk.name,
        Vec::new(),
        "",
        Vec::new(),
        "drop",
    ))
}

pub fn create_trigger(table: &SqlTable, naming: &StatementNaming, key: &str) -> CreateTriggerStatement {
    CreateTriggerStatement::new(
        table.table_name.clone(),
        CreateTriggerStatement::name_of(&table_stem(table), naming),
        column_name(naming, table, "updated"),
        column_name(naming, table, key),
    )
}

pub fn drop_routine(name: impl AsRef<str>) -> DropRoutineStatement {
    DropRoutineStatement::new(name)
}

fn column_of(naming: &StatementNaming, table: &SqlTable, field: &SpecTypeField) -> Result<Column> {
    let converter_field = field.converter_field();
    let generated = uses_generated_id_column(table, field);
    let named = UniqueConstraint::name_of(&table_stem(table), naming, &[&field_stem(table, &field.name), "default_constraint"]);
    let from_spec = converter_field.default_value.clone();
    let identity = generated && from_spec.is_none();
    let keys = table_identity(table);
    let mut column = Column::new(
        column_name(naming, table, &field.name),
        converter_field.type_name.clone(),
    )
    .field(converter_field);
    if let Some(expr) = from_spec {
        column = column.default(ColumnDefault::new(expr, Some(named.as_str())));
    }
    if !field.is_nullable || keys.iter().any(|k| k == &field.name) {
        column = column.not_null(NotNull::new(None));
    }
    if identity {
        column = column.identity();
    }
    Ok(column)
}
