import { createHash } from "node:crypto";
import type { SeedRow, SeedValue } from "@deterministic-code/deterministic-generators-common/parser";
import { isPkField } from "@deterministic-code/generators-common/spec-types";
import { CreateTableStatement, SqlSeedStatement, type SpecField, type StatementNaming } from "@deterministic-code/datasources";
import { renderSql, type SqlDialect } from "./sql-dialect.ts";
import { converterFieldOf } from "./converter-field.ts";
import {
  fieldStem,
  isGeneratedIdentity,
  overlayOf,
  tableIdentity,
  usesGeneratedIdColumn,
  type LiveTable,
} from "./sql-schema.ts";

const SEED_UUID_NAMESPACE = "9b3a8e6c-2f1d-4a5b-8c9d-1e2f3a4b5c6d";

const pkType = (table: LiveTable): string => {
  const field = table.fields.find((f) => isPkField(f, table, overlayOf(table)));
  if (field === undefined) throw new Error(`${table.name}: missing primary key`);
  return field.type;
};

export const seedUuid = (tableName: string, id: number): string => {
  const bytes = Buffer.from(
    createHash("sha1")
      .update(
        Buffer.concat([
          Buffer.from(SEED_UUID_NAMESPACE.replace(/-/g, ""), "hex"),
          Buffer.from(`${tableName}:${id}`, "utf8"),
        ]),
      )
      .digest()
      .subarray(0, 16),
  );
  bytes[6] = (bytes[6] & 0x0f) | 0x50;
  bytes[8] = (bytes[8] & 0x3f) | 0x80;
  const hex = bytes.toString("hex");
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20, 32)}`;
};

const idValue = (table: LiveTable, id: number): unknown => {
  const t = pkType(table);
  if (t === "uuid") return seedUuid(table.name, id);
  if (t === "string") return String(id);
  return id;
};

const colsForRow = (table: LiveTable, row: Record<string, SeedValue>): string[] => {
  const names = new Set(table.fields.map((f) => f.name));
  const generated = isGeneratedIdentity(table) ? tableIdentity(table) : [];
  return [
    ...generated.filter((k) => names.has(k)),
    ...(names.has("uuid") && !generated.includes("uuid") ? ["uuid"] : []),
    ...Object.keys(row).filter((k) => !generated.includes(k) && k !== "uuid"),
  ];
};

const columnOf = (
  table: LiveTable,
  naming: StatementNaming,
  logical: string,
  seed: SeedRow,
  tables: readonly LiveTable[],
): { column: string; field: SpecField; value: unknown } => {
  const field = table.fields.find((f) => f.name === logical);
  if (field === undefined) throw new Error(`${table.name}: missing field "${logical}"`);
  const spec = converterFieldOf(field, tables);
  const generated = isGeneratedIdentity(table) ? tableIdentity(table) : [];
  const value = generated.includes(logical)
    ? idValue(table, seed.id)
    : logical === "uuid"
      ? seedUuid(table.name, seed.id)
      : seed.row[logical];
  return { column: CreateTableStatement.columnName(fieldStem(table, logical), naming), field: spec, value };
};

/** Per-table seed SQL blocks for the initial migration (`-- Seeds: <table>`). */
export const seedSections = (
  dialect: SqlDialect,
  tables: LiveTable[],
  seeds: Map<string, SeedRow[]>,
  naming: StatementNaming,
): string[] => {
  const lines: string[] = [];
  for (const table of tables) {
    const rows = seeds.get(table.name) ?? [];
    if (rows.length === 0) continue;
    const pk = table.fields.find((field) => field.name === tableIdentity(table)[0]);
    const identity =
      pk != null && usesGeneratedIdColumn(table, pk) && pk.defaultValue == null;
    lines.push(`-- Seeds: ${table.tableName}`);
    for (const seed of rows) {
      const cols = colsForRow(table, seed.row);
      const columns = cols.map((c) => columnOf(table, naming, c, seed, tables));
      lines.push(
        renderSql(
          dialect,
          new SqlSeedStatement(table.tableName, columns, "insert", identity, pk ? CreateTableStatement.columnName(fieldStem(table, pk.name), naming) : undefined),
        ),
      );
    }
  }
  return lines;
};

export const addedSeeds = (
  previous: Map<string, SeedRow[]>,
  current: Map<string, SeedRow[]>,
): Map<string, SeedRow[]> => {
  const added = new Map<string, SeedRow[]>();
  for (const [table, rows] of current) {
    const ids = new Set((previous.get(table) ?? []).map((row) => row.id));
    const next = rows.filter((row) => !ids.has(row.id));
    if (next.length > 0) added.set(table, next);
  }
  return added;
};

export const seedDeletes = (
  dialect: SqlDialect,
  tables: LiveTable[],
  seeds: Map<string, SeedRow[]>,
  naming: StatementNaming,
): string[] => {
  const lines: string[] = [];
  for (const table of tables) {
    const rows = seeds.get(table.name) ?? [];
    if (rows.length === 0) continue;
    const id = tableIdentity(table)[0];
    if (id === undefined) throw new Error(`${table.name}: missing primary key`);
    const field = table.fields.find((f) => f.name === id);
    if (field === undefined) throw new Error(`${table.name}: missing primary key field "${id}"`);
    lines.push(`-- Seeds: ${table.tableName}`);
    for (const seed of rows)
      lines.push(
        renderSql(
          dialect,
          new SqlSeedStatement(
            table.tableName,
            [
              {
                column: CreateTableStatement.columnName(fieldStem(table, id), naming),
                field: converterFieldOf(field, tables),
                value: idValue(table, seed.id),
              },
            ],
            "delete",
          ),
        ),
      );
  }
  return lines;
};
