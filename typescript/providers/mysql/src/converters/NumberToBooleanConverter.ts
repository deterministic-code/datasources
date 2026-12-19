import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";

export class NumberToBooleanConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (typeof from !== "number") throw new DatasourceError(`Cannot convert ${typeof from} to boolean`);
    return from !== 0;
  };
  reverseConvert = (to: Value): Value => to;
}
