import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";

export class StringToNumberConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (typeof from !== "string") throw new DatasourceError(`Cannot convert ${typeof from} to number`);
    if (from.trim() === "") throw new DatasourceError(`Cannot convert ${typeof from} to number`);
    const number = Number(from);
    if (!Number.isFinite(number)) throw new DatasourceError(`Cannot convert ${typeof from} to number`);
    return number;
  };
  reverseConvert = (to: Value): Value => to;
}
