import type { Value, Cells } from "./Value.ts";
import { TypeConverter } from "./TypeConverter.ts";
import type { Constructable } from "./Constructable.ts";
import type { IMapper } from "../mappers/IMapper.ts";
import { IdentityMapper } from "../mappers/IdentityMapper.ts";
import { identityKey } from "../identity.ts";

const scalarId = (value: Value | object | undefined, names: readonly string[]): Value | undefined => {
  if (value === undefined || value === null || typeof value !== "object")
    return value === undefined ? undefined : (value as Value);
  for (const name of [...names, "Id", "id"]) {
    const key = identityKey(value, name);
    if (key !== value) return key as Value;
  }
  return undefined;
};

const asNumber = (value: Value): Value => {
  if (value === "") return value;
  const number = Number(value);
  return Number.isFinite(number) ? number : value;
};

const asBoolean: Record<string, (value: Value) => Value> = {
  number: (value) => (value as number) !== 0,
  string: (value) => (value === "true" ? true : value === "false" ? false : value),
};

const coerceCell: Record<string, Record<string, (value: Value) => Value>> = {
  boolean: asBoolean,
  number: { string: asNumber },
};

export class MetaDataRowTypeConverter<T = Cells> extends TypeConverter<T, Cells> {
  fields: Record<string, TypeConverter<Value, Value>>;
  references = new Set<string>();
  referenceColumns: IMapper<string, string> = new IdentityMapper<string>();
  ids: string[] = [];
  private lastType: Constructable<T> | undefined;
  private lastKeys: string[] | undefined;
  private lastConverters: (TypeConverter<Value, Value> | undefined)[] | undefined;
  private lastKinds: string[] | undefined;

  constructor(fields: Record<string, TypeConverter<Value, Value>> = {}) {
    super();
    this.fields = { ...fields };
  }

  convert = (row: Cells, type?: Constructable<T>): T => {
    const dest = (type ? new type() : {}) as T;
    const record = dest as Record<string, Value | object>;
    const keys = Object.keys(row);
    const { converters, kinds } = this.plan(keys, type, record);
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
      const converter = converters[index];
      if (converter) {
        record[key] = converter.convert(value);
        continue;
      }
      const coerce = coerceCell[kinds[index]!]?.[typeof value];
      record[key] = coerce ? coerce(value) : value;
    }
    return dest;
  };

  private plan(
    keys: string[],
    type: Constructable<T> | undefined,
    record: Record<string, Value | object>,
  ): { converters: (TypeConverter<Value, Value> | undefined)[]; kinds: string[] } {
    if (
      this.lastKeys &&
      this.lastConverters &&
      this.lastKinds &&
      this.lastType === type &&
      this.lastKeys.length === keys.length &&
      this.lastKeys.every((key, index) => key === keys[index])
    )
      return { converters: this.lastConverters, kinds: this.lastKinds };
    this.lastType = type;
    this.lastKeys = keys;
    this.lastConverters = keys.map((key) => this.fields[key]);
    this.lastKinds = keys.map((key) => typeof record[key]);
    return { converters: this.lastConverters, kinds: this.lastKinds };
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
