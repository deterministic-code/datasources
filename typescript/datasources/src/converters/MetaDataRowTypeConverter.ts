import type { Value, Cells } from "./Value.ts";
import { TypeConverter } from "./TypeConverter.ts";
import type { Constructable } from "./Constructable.ts";
import type { IMapper } from "../mappers/IMapper.ts";
import { IdentityMapper } from "../mappers/IdentityMapper.ts";
import { identityKey } from "../identity.ts";
import type { Schema } from "../Schema.ts";

const scalarId = (value: Value | object | undefined, names: readonly string[]): Value | undefined => {
  if (value === undefined || value === null || typeof value !== "object")
    return value === undefined ? undefined : (value as Value);
  for (const name of [...names, "Id", "id"]) {
    const key = identityKey(value, name);
    if (key !== value) return key as Value;
  }
  return undefined;
};

export class MetaDataRowTypeConverter<T = Cells> extends TypeConverter<T, Cells> {
  fields: Record<string, TypeConverter<Value, Value>>;
  schema: Schema | undefined;
  references = new Set<string>();
  referenceColumns: IMapper<string, string> = new IdentityMapper<string>();
  ids: string[] = [];
  private lastType: Constructable<T> | undefined;
  private lastKeys: string[] | undefined;
  private lastConverters: (TypeConverter<Value, Value> | undefined)[] | undefined;

  constructor(fields: Record<string, TypeConverter<Value, Value>> = {}) {
    super();
    this.fields = { ...fields };
  }

  convert = (row: Cells, type?: Constructable<T>): T => {
    const dest = (type ? new type() : {}) as T;
    const record = dest as Record<string, Value | object>;
    const types = this.schema?.types();
    const keys = this.keysOf(row, type);
    const converters = this.lastConverters!;
    for (let index = 0; index < keys.length; index++) {
      const key = keys[index]!;
      const value = row[key] as Value;
      if (this.references.size > 0 && this.references.has(key)) {
        const current = record[key];
        const target = current !== null && typeof current === "object" && !Array.isArray(current)
          ? current as Record<string, Value>
          : {};
        const id = this.ids.find((name) => name in target) ?? ("Id" in target ? "Id" : "id");
        target[id] = value;
        record[key] = target;
        continue;
      }
      if (nested(record[key]) && (types === undefined || types[key] === undefined)) continue;
      const converter = converters[index];
      record[key] = converter ? converter.convert(value) : value;
    }
    return dest;
  };

  private keysOf(row: Cells, type: Constructable<T> | undefined): string[] {
    if (this.lastKeys && this.lastConverters && this.lastType === type && sameKeys(row, this.lastKeys))
      return this.lastKeys;
    const keys = Object.keys(row);
    this.lastType = type;
    this.lastKeys = keys;
    this.lastConverters = keys.map((key) => this.fields[key]);
    return keys;
  }

  reverseConvert = (row: T): Cells => {
    const cells: Cells = {};
    for (const [key, value] of Object.entries(row as Record<string, Value | object>)) {
      if (Array.isArray(value)) continue;
      if (
        value !== null &&
        typeof value === "object" &&
        !(value instanceof Date) &&
        !(value instanceof Uint8Array) &&
        !this.references.has(key)
      )
        continue;
      if (this.references.has(key)) {
        const id = scalarId(value, this.ids);
        if (id !== undefined && id !== null) cells[this.referenceColumns.map(key)] = this.converted(key, id);
        continue;
      }
      const converter = this.fields[key];
      cells[key] = converter ? converter.reverseConvert(value as Value) : (value as Value);
    }
    return cells;
  };

  private converted = (key: string, value: Value): Value => {
    const converter = this.fields[key];
    return converter ? converter.reverseConvert(value) : value;
  };
};

const nested = (value: Value | object | undefined): boolean =>
  Array.isArray(value) ||
  (value !== null &&
    typeof value === "object" &&
    !(value instanceof Date) &&
    !(value instanceof Uint8Array));

const sameKeys = (row: Cells, keys: string[]): boolean => {
  let index = 0;
  for (const key in row) {
    if (index === keys.length || keys[index] !== key) return false;
    index++;
  }
  return index === keys.length;
};
