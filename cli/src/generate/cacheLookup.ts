import { seedUuid } from "@deterministic-code/datasources-code-generators/sql/common/seed-generator";
import { identityColumns } from "@deterministic-code/generators-common/spec-types";
import { DeterministicDefaultValueConverter } from "@deterministic-code/generators-common/deterministic-default-value-converter";
import type { DatasourceTable, IDeterministic, Type } from "@deterministic-code/deterministic-generators-common/parser";
import type { TypeOptions } from "./typeOptions.ts";

export type CacheCell = { field: string; type: string; value: unknown; nullable: boolean };

export type CacheRow = CacheCell[];

const idValue = (type: string, id: number): unknown => (type === "string" ? String(id) : id);

const hexOf = (bytes: number[]): string =>
  bytes.map((byte) => Number(byte).toString(16).padStart(2, "0")).join("");

export const specDefaultText = (type: string, value: unknown): string | undefined => {
  if (value === null || value === undefined) return undefined;
  const raw = type === "binary" && Array.isArray(value) ? hexOf(value as number[]) : value;
  const parsed = DeterministicDefaultValueConverter.parse(type, raw);
  const token = DeterministicDefaultValueConverter.spec[type]?.[parsed.token];
  const arg = parsed.arg === undefined ? "" : String(parsed.arg);
  return token?.specText === undefined ? parsed.token : token.specText(arg);
};

export const convertCacheExpr = (
  converter: { convert(specType: string, text: string): string | null },
  type: string,
  value: unknown,
  absent: string,
): string => {
  const text = specDefaultText(type, value);
  if (text === undefined) return absent;
  return converter.convert(type, text) ?? absent;
};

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
