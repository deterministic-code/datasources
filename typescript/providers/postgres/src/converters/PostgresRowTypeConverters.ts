import { type Value, type RowTypeConverters } from "@deterministic-code/datasources";
import { NumberToBooleanConverter } from "./NumberToBooleanConverter.ts";
import { BooleanToNumberConverter } from "./BooleanToNumberConverter.ts";
import { StringToDateConverter } from "./StringToDateConverter.ts";
import { DateToStringConverter } from "./DateToStringConverter.ts";
import { NumberToStringConverter } from "./NumberToStringConverter.ts";
import { StringToDecimalStringConverter } from "./StringToDecimalStringConverter.ts";
import { BinaryToStringConverter } from "./BinaryToStringConverter.ts";
import { StringToNumberConverter } from "./StringToNumberConverter.ts";
import { StringToIntegerConverter } from "./StringToIntegerConverter.ts";
import { NumberToIntegerConverter } from "./NumberToIntegerConverter.ts";
import { StringToBinaryConverter, isBase64 } from "./StringToBinaryConverter.ts";

export const PostgresRowTypeConverters: RowTypeConverters = {
  number: {
    boolean: new NumberToBooleanConverter(),
    string: new NumberToStringConverter(),
    integer: new NumberToIntegerConverter(),
  },
  boolean: {
    number: new BooleanToNumberConverter(),
  },
  string: {
    Date: new StringToDateConverter(),
    string: new StringToDecimalStringConverter(),
    number: new StringToNumberConverter(),
    integer: new StringToIntegerConverter(),
    Uint8Array: new StringToBinaryConverter(),
  },
  Date: {
    string: new DateToStringConverter(),
  },
  Uint8Array: {
    string: new BinaryToStringConverter(),
  },
};

const pair = (source: string, destination: string, value: Value): Value =>
  PostgresRowTypeConverters[source]?.[destination]?.convert(value) ?? value;

export const reverse = (value: Value): Value =>
  typeof value === "boolean"
    ? pair("boolean", "number", value)
    : value instanceof Date
      ? pair("Date", "string", value)
      : typeof value === "string" && isBase64(value)
        ? pair("string", "Uint8Array", value)
        : value;
