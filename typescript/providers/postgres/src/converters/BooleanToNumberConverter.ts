import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";

export class BooleanToNumberConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (typeof from !== "boolean") throw new DatasourceError(`Cannot convert ${typeof from} to number`);
    return from ? 1 : 0;
  };
  reverseConvert = (to: Value): Value => to;
}
