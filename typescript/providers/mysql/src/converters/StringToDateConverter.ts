import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";

const utcDate = (text: string): Date => {
  const iso = /[zZ]|[+-]\d{2}:\d{2}$/.test(text)
    ? text
    : `${text.includes("T") ? text : text.replace(" ", "T")}Z`;
  return new Date(iso);
};

export class StringToDateConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (typeof from !== "string") throw new DatasourceError(`Cannot convert ${typeof from} to Date`);
    return utcDate(from);
  };
  reverseConvert = (to: Value): Value => to;
}
