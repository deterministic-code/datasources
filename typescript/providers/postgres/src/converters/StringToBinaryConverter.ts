import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";

export const isBase64 = (value: string): boolean => {
  const text = value.trim();
  return (
    text.length >= 4 &&
    text.length % 4 === 0 &&
    text.includes("=") &&
    /^[A-Za-z0-9+/]+=*$/.test(text) &&
    Buffer.from(text, "base64").toString("base64") === text
  );
};

const hex = (text: string): Uint8Array | undefined => {
  const digits = text.trim();
  if (!/^\\x[0-9a-fA-F]*$/i.test(digits) || (digits.length & 1) !== 0) return undefined;
  return Uint8Array.from(Buffer.from(digits.slice(2), "hex"));
};

export class StringToBinaryConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (typeof from !== "string") throw new DatasourceError(`Cannot convert ${typeof from} to Uint8Array`);
    if (isBase64(from)) return Uint8Array.from(Buffer.from(from, "base64"));
    return hex(from) ?? Uint8Array.from(Buffer.from(from, "latin1"));
  };
  reverseConvert = (to: Value): Value => to;
}
