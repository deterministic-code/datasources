import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";

export class IntegerConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => (typeof from === "string" ? parse(from) : from);

  reverseConvert = (to: Value): Value => to;
}

function parse(text: string): Value {
  let i = 0;
  const sign = text[i] === "-" ? -1 : 1;
  if (text[i] === "+" || text[i] === "-") i++;
  let value = 0;
  let digits = 0;
  while (i < text.length) {
    const d = text.charCodeAt(i) - 48;
    if (d < 0 || d > 9) break;
    value = value * 10 + d;
    digits++;
    i++;
  }
  if (digits === 0) throw fail(text);
  if (i === text.length) return sign * value;
  if (text[i] !== ".") throw fail(text);
  i++;
  let zeros = 0;
  while (i < text.length && text[i] === "0") {
    zeros++;
    i++;
  }
  if (zeros === 0 || i !== text.length) throw fail(text);
  return sign * value;
}

function fail(text: string): never {
  throw new DatasourceError(`"${text}" is not a long`);
}
