import { parametersToRecord, type Value, type Parameter } from "@deterministic-code/datasources";
import { isBase64 } from "./converters/StringToBinaryConverter.ts";
import { isIsoDate } from "./converters/DateTimeConverter.ts";
import { reverse } from "./converters/PostgresRowTypeConverters.ts";
import type { Scalar, Wire } from "./scalar.ts";

const NAME = /\$([A-Za-z_][A-Za-z0-9_]*)/g;
const CACHE_LIMIT = 256;
const rewrites = new Map<string, { text: string; names: string[] }>();

const quoteMixedCase = (sql: string): string =>
  sql.replace(/\$[A-Za-z_][A-Za-z0-9_]*|'[^']*'|"[^"]*"|`[^`]*`|\b[A-Za-z_][A-Za-z0-9_]*\b/g, (token) =>
    token.startsWith("$") || token.startsWith("'") || token.startsWith("\"") || token.startsWith("`")
      || !/[A-Z]/.test(token) || !/[a-z]/.test(token)
      ? token
      : `"${token}"`,
  );

const rewrite = (sql: string): { text: string; names: string[] } => {
  const hit = rewrites.get(sql);
  if (hit) return hit;
  const names: string[] = [];
  const indexOf = new Map<string, number>();
  const text = quoteMixedCase(sql).replace(NAME, (_match, name: string) => {
    let index = indexOf.get(name);
    if (index === undefined) {
      index = names.length;
      indexOf.set(name, index);
      names.push(name);
    }
    return `$${index + 1}`;
  });
  const layout = { text, names };
  rewrites.set(sql, layout);
  if (rewrites.size > CACHE_LIMIT) rewrites.delete(rewrites.keys().next().value!);
  return layout;
};

const wire = (value: Scalar): Wire =>
  typeof value !== "string"
    ? value
    : isIsoDate(value)
      ? new Date(value)
      : isBase64(value)
        ? Uint8Array.from(Buffer.from(value, "base64"))
        : value;

export const toPostgres = (
  sql: string,
  params?: Record<string, Scalar>,
): { text: string; values: Wire[] } => {
  const { text, names } = rewrite(sql);
  return { text, values: names.map((name) => wire(params?.[name] ?? null)) };
};

export const bindParameters = (
  parameters?: Parameter[] | null,
): Record<string, Scalar> => {
  const record = parametersToRecord(parameters);
  const bound: Record<string, Scalar> = {};
  for (const [name, value] of Object.entries(record))
    bound[name] = reverse(value as Value) as Scalar;
  return bound;
};
