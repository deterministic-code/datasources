import type { Constructable } from "./converters/Constructable.ts";
import { DeterministicTypeMapper } from "./mappers/DeterministicTypeMapper.ts";
import { Schema, type SchemaColumn } from "./Schema.ts";

export class SchemaOf {
  static from = <T>(type: Constructable<T>): Schema => new Schema(columns(type, new Set()));
}

const columns = (type: Constructable<unknown>, seen: Set<Constructable<unknown>>): Record<string, SchemaColumn> => {
  if (type === Object || seen.has(type)) return {};
  seen.add(type);
  const mapper = new DeterministicTypeMapper();
  const instance = new type() as Record<string, unknown>;
  const collected: Record<string, SchemaColumn> = {};
  for (const [name, value] of Object.entries(instance)) {
    const mapped = mapper.map(kindOf(value));
    if (mapped) {
      collected[name] ??= { type: mapped, nullable: false, hasDefault: false };
      continue;
    }
    const nested = nestedType(value);
    if (!nested) continue;
    for (const [key, column] of Object.entries(columns(nested, seen)))
      collected[key] ??= column;
  }
  return collected;
};

const nestedType = (value: unknown): Constructable<unknown> | undefined => {
  if (Array.isArray(value)) {
    const first = value[0];
    return first && typeof first === "object" && first.constructor !== Object
      ? (first.constructor as Constructable<unknown>)
      : undefined;
  }
  if (value instanceof Date || value instanceof Uint8Array || value === null || typeof value !== "object")
    return undefined;
  const type = value.constructor as Constructable<unknown>;
  return type === Object ? undefined : type;
};

const kindOf = (value: unknown): string =>
  value instanceof Date
    ? "Date"
    : value instanceof Uint8Array
      ? "Uint8Array"
      : typeof value === "boolean"
        ? "boolean"
        : typeof value === "number"
          ? "number"
          : typeof value === "bigint"
            ? "bigint"
            : "";
