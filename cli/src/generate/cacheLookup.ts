import { seedUuid } from "@deterministic-code/datasources-code-generators/sql/common/seed-generator";
import { identityColumns } from "@deterministic-code/generators-common/spec-types";
import type { DatasourceTable, IDeterministic, Type } from "@deterministic-code/deterministic-generators-common/parser";
import type { TypeOptions } from "./typeOptions.ts";

export type CacheCell = { field: string; type: string; value: unknown; nullable: boolean };

export type CacheRow = CacheCell[];

const idValue = (type: string, id: number): unknown => (type === "string" ? String(id) : id);

export const cacheRowsOf = (
  authored: Type,
  table: DatasourceTable,
  shape: Type,
  spec: IDeterministic,
  opts: TypeOptions,
  readonly: boolean,
): CacheRow[] | undefined => {
  if (!opts.cacheLookup) return undefined;
  if (!readonly) throw new Error(`${authored.name}: cache_lookup requires readonly_lookup`);
  const rows = spec.datasourceSeeds.get(table.name) ?? spec.datasourceSeeds.get(authored.name) ?? [];
  if (rows.length === 0) throw new Error(`${authored.name}: cache_lookup needs seed rows`);
  const ids = identityColumns(shape, table);
  const fields = new Map(shape.fields.map((field) => [field.name, field]));
  return rows.map((seed) => {
    const cells: CacheCell[] = [];
    const seen = new Set<string>();
    const add = (field: string, type: string, value: unknown, nullable: boolean): void => {
      if (seen.has(field)) return;
      seen.add(field);
      cells.push({ field, type, value, nullable });
    };
    for (const name of ids) {
      const field = fields.get(name);
      const type = field?.type ?? "integer";
      add(name, type, type === "uuid" ? seedUuid(table.name, seed.id) : idValue(type, seed.id), field?.isNullable === true);
    }
    if (fields.has("uuid") && !ids.includes("uuid")) {
      add("uuid", "uuid", seedUuid(table.name, seed.id), fields.get("uuid")?.isNullable === true);
    }
    for (const [key, value] of Object.entries(seed.row)) {
      const field = fields.get(key);
      if (field === undefined) continue;
      add(key, field.type, value, field.isNullable === true);
    }
    return cells;
  });
};

const quote = (text: string): string => JSON.stringify(text);

export const cacheLiteral = (
  dialect: "csharp" | "typescript" | "rust",
  type: string,
  value: unknown,
  nullable = false,
): string => {
  if (value === null || value === undefined) {
    return dialect === "rust" ? "None" : "null";
  }
  const wrap = (text: string): string => (dialect === "rust" && nullable ? `Some(${text})` : text);
  if (type === "uuid") {
    const text = String(value);
    if (dialect === "csharp") return `new System.Guid(${quote(text)})`;
    if (dialect === "rust") return wrap(`datasources::uuid::Uuid::parse_str(${quote(text)}).expect("uuid")`);
    return quote(text);
  }
  if (type === "datetime") {
    const text = String(value);
    if (dialect === "csharp") {
      return `System.DateTime.Parse(${quote(text)}, System.Globalization.CultureInfo.InvariantCulture, System.Globalization.DateTimeStyles.RoundtripKind)`;
    }
    if (dialect === "rust") {
      return wrap(
        `datasources::chrono::DateTime::parse_from_rfc3339(${quote(text)}).expect("datetime").with_timezone(&datasources::chrono::Utc)`,
      );
    }
    return `new Date(${quote(text)})`;
  }
  if (type === "boolean") return wrap(value === true || value === "true" ? "true" : "false");
  if (type === "integer" || type === "biginteger" || type === "float" || type === "decimal") {
    return wrap(String(value));
  }
  if (type === "binary") {
    const bytes = Array.isArray(value) ? value : [];
    if (dialect === "csharp") return `new byte[] { ${bytes.join(", ")} }`;
    if (dialect === "rust") return wrap(`vec![${bytes.join(", ")}]`);
    return quote(Buffer.from(bytes as number[]).toString("base64"));
  }
  const text = quote(String(value));
  return wrap(dialect === "rust" ? `${text}.into()` : text);
};
