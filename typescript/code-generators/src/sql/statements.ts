import {
  ColumnDefault,
  CreateIndexStatement,
  CreateTableStatement,
  CreateTriggerStatement,
  DropIndexStatement,
  DropRoutineStatement,
  DropTableStatement,
  DropTriggerStatement,
  ForeignKey,
  ForeignKeyStatement,
  NotNull,
  PrimaryKey,
  UniqueConstraint,
  type Column,
  type StatementNaming,
} from "@deterministic-code/datasources";
import type { DatasourceIndex, TypeField } from "@deterministic-code/deterministic-generators-common/parser";
import { isPkField } from "@deterministic-code/generators-common/spec-types";
import { converterFieldOf } from "./common/converter-field.ts";
import {
  fieldOverlay,
  fieldStem,
  overlayOf,
  referencePairs,
  referenceTarget,
  resolveReference,
  tableIdentity,
  tableOf,
  tableStem,
  usesGeneratedIdColumn,
  type LiveTable,
  type SqlTable,
} from "./common/sql-schema.ts";
export const columnOf = (
  naming: StatementNaming,
  table: LiveTable,
  field: TypeField,
  tables: readonly SqlTable[],
): Column => {
  const converterField = converterFieldOf(field, tables);
  const generated = usesGeneratedIdColumn(table, field);
  const named = UniqueConstraint.nameOf(
    tableStem(table), naming, fieldStem(table, field.name), "default_constraint",
  );
  const fromSpec = converterField.defaultValue;
  const identity = generated && fromSpec == null;
  const keys = tableIdentity(table);
  return {
    name: CreateTableStatement.columnName(fieldStem(table, field.name), naming),
    type: converterField.type,
    ...(fromSpec != null ? { default: new ColumnDefault(String(fromSpec), named) } : {}),
    ...(!field.isNullable || keys.includes(field.name) ? { notNull: new NotNull() } : {}),
    ...(identity ? { identity: true } : {}),
    field: converterField,
  };
};

export const createTableStatementOf = (
  table: LiveTable,
  naming: StatementNaming,
  tables: readonly SqlTable[],
): CreateTableStatement => {
  const keys = tableIdentity(table);
  const columns = table.fields.map((field) => columnOf(naming, table, field, tables));
  const stem = tableStem(table);
  const uniques = table.fields
    .filter((field) => fieldOverlay(table, field.name)?.isUnique === true || field.name === "uuid")
    .map(
      (field) =>
        new UniqueConstraint(
          UniqueConstraint.nameOf(stem, naming, fieldStem(table, field.name), "unique_constraint"),
          [CreateTableStatement.columnName(fieldStem(table, field.name), naming)],
        ),
    );
  const foreignKeys = foreignKeysOf(naming, tables, table);
  const pk =
    keys.length > 1
      ? [new PrimaryKey(PrimaryKey.nameOf(stem, naming, "primary_key"), keys.map((key) => CreateTableStatement.columnName(fieldStem(table, key), naming)))]
      : keys.length === 1 && table.fields.some((field) => isPkField(field, table, overlayOf(table)))
        ? [new PrimaryKey(PrimaryKey.nameOf(stem, naming, "primary_key"), [CreateTableStatement.columnName(fieldStem(table, keys[0]!), naming)])]
        : [];
  return new CreateTableStatement(table.tableName, columns, [...pk, ...uniques, ...foreignKeys]);
};

export const createIndexStatementOf = (
  naming: StatementNaming,
  table: LiveTable,
  idx: DatasourceIndex,
): CreateIndexStatement =>
  new CreateIndexStatement(
    CreateIndexStatement.nameOf(tableStem(table), naming, idx.name, "index"),
    table.tableName,
    idx.fields.map((column) => CreateTableStatement.columnName(fieldStem(table, column), naming)),
    idx.isUnique,
  );

export const dropTableStatementOf = (table: string): DropTableStatement =>
  new DropTableStatement(table);

export const dropIndexStatementOf = (name: string, table: string): DropIndexStatement =>
  new DropIndexStatement(name, table);

export const dropTriggerStatementOf = (name: string, table: string): DropTriggerStatement =>
  new DropTriggerStatement(name, table);

export const uniqueConstraintOf = (
  naming: StatementNaming,
  table: LiveTable,
  field: TypeField,
): UniqueConstraint =>
  new UniqueConstraint(
    UniqueConstraint.nameOf(tableStem(table), naming, fieldStem(table, field.name), "unique_constraint"),
    [CreateTableStatement.columnName(fieldStem(table, field.name), naming)],
  );

const foreignKeysOf = (
  naming: StatementNaming,
  tables: readonly SqlTable[],
  table: LiveTable,
): ForeignKey[] => {
  const fields = table.fields.filter((field) => referencePairs(field.references).length === 1);
  const groups = new Map<string, TypeField[]>();
  for (const field of fields) {
    const ref = resolveReference(tables, naming, field);
    const group = groups.get(ref.tableName) ?? [];
    group.push(field);
    groups.set(ref.tableName, group);
  }
  const keys: ForeignKey[] = [];
  for (const [tableName, group] of groups) {
    const logical = referenceTarget(group[0]!.references!)[0];
    const target = tableOf(tables, logical);
    const pk = tableIdentity(target).map((col) => CreateTableStatement.columnName(fieldStem(target, col), naming));
    const refs = group.map((field) => resolveReference(tables, naming, field));
    const distinct = [...new Set(refs.map((item) => item.columnName))];
    const coversPk =
      pk.length > 1 && distinct.length === pk.length && pk.every((col) => distinct.includes(col)) && group.length === pk.length;
    if (coversPk) {
      const byRef = new Map(refs.map((item, i) => [item.columnName, group[i]!] as const));
      const local = pk.map((col) => CreateTableStatement.columnName(fieldStem(table, byRef.get(col)!.name), naming));
      keys.push(
        new ForeignKey(
          ForeignKey.nameOf(tableStem(table), naming, "parent", "foreign_key"),
          local,
          tableName,
          pk,
        ),
      );
      continue;
    }
    for (const field of group) keys.push(foreignKeyOf(naming, tables, table, field));
  }
  return keys;
};

export const foreignKeyOf = (
  naming: StatementNaming,
  tables: readonly SqlTable[],
  table: LiveTable,
  field: TypeField,
): ForeignKey => {
  const ref = resolveReference(tables, naming, field);
  return new ForeignKey(
    ForeignKey.nameOf(tableStem(table), naming, fieldStem(table, field.name), "foreign_key"),
    [CreateTableStatement.columnName(fieldStem(table, field.name), naming)],
    ref.tableName,
    [ref.columnName],
  );
};

export const addForeignKeyStatementOf = (
  naming: StatementNaming,
  tables: readonly SqlTable[],
  table: LiveTable,
  field: TypeField,
): ForeignKeyStatement => {
  const fk = foreignKeyOf(naming, tables, table, field);
  return new ForeignKeyStatement(
    table.tableName,
    fk.name,
    fk.columns,
    fk.referencesTable,
    fk.referencesColumns,
    "add",
    undefined,
    undefined,
    createTableStatementOf(table, naming, tables),
  );
};

export const dropForeignKeyStatementOf = (
  naming: StatementNaming,
  tables: readonly SqlTable[],
  table: LiveTable,
  field: TypeField,
): ForeignKeyStatement =>
  new ForeignKeyStatement(table.tableName, foreignKeyOf(naming, tables, table, field).name, [], "", [], "drop");

export const createTriggerStatementOf = (
  table: LiveTable,
  naming: StatementNaming,
  key: string,
): CreateTriggerStatement =>
  new CreateTriggerStatement(
    table.tableName,
    CreateTriggerStatement.nameOf(tableStem(table), naming),
    CreateTableStatement.columnName(fieldStem(table, "updated"), naming),
    CreateTableStatement.columnName(fieldStem(table, key), naming),
  );

export const dropRoutineStatementOf = (name: string): DropRoutineStatement =>
  new DropRoutineStatement(name);
