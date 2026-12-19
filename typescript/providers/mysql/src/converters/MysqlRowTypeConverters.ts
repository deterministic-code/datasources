import { type Value, type TypeConverter } from "@deterministic-code/datasources";
import { BinaryConverter } from "./BinaryConverter.ts";
import { BoolConverter } from "./BoolConverter.ts";
import { DateTimeConverter } from "./DateTimeConverter.ts";
import { DecimalConverter } from "./DecimalConverter.ts";
import { FloatConverter } from "./FloatConverter.ts";
import { UuidConverter } from "./UuidConverter.ts";

export const MysqlRowTypeConverters: Record<string, TypeConverter<Value, Value>> = {
  boolean: new BoolConverter(),
  datetime: new DateTimeConverter(),
  uuid: new UuidConverter(),
  decimal: new DecimalConverter(),
  float: new FloatConverter(),
  binary: new BinaryConverter(),
};

export const reverse = (value: Value): Value =>
  typeof value === "boolean"
    ? MysqlRowTypeConverters.boolean.reverseConvert(value)
    : value instanceof Date
      ? MysqlRowTypeConverters.datetime.reverseConvert(value)
      : value instanceof Uint8Array
        ? MysqlRowTypeConverters.binary.reverseConvert(value)
        : value;
