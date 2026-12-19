import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";

export class StringToDateConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (typeof from !== "string") throw new DatasourceError(`Cannot convert ${typeof from} to Date`);
    return new Date(from);
  };
  reverseConvert = (to: Value): Value => to;
}
