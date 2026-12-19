import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";

const hex = (bytes: Uint8Array): string =>
  [...bytes].map((byte) => byte.toString(16).padStart(2, "0")).join("");

const uuidText = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

export class BinaryToStringConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (!(from instanceof Uint8Array))
      throw new DatasourceError(`Cannot convert ${typeof from} to string`);
    if (from.length === 16) {
      const body = hex(from);
      return `${body.slice(0, 8)}-${body.slice(8, 12)}-${body.slice(12, 16)}-${body.slice(16, 20)}-${body.slice(20)}`;
    }
    const text = Buffer.from(from).toString("utf8");
    return uuidText.test(text) ? text : from;
  };
  reverseConvert = (to: Value): Value => to;
}
