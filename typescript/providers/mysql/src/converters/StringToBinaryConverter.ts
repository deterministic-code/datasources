import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";

const isBase64 = (text: string): boolean =>
  text.length % 4 === 0 && /^[A-Za-z0-9+/]*={0,2}$/.test(text);

export class StringToBinaryConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (typeof from !== "string") throw new DatasourceError(`Cannot convert ${typeof from} to Uint8Array`);
    return Uint8Array.from(Buffer.from(from, isBase64(from) ? "base64" : "latin1"));
  };
  reverseConvert = (to: Value): Value => to;
}
