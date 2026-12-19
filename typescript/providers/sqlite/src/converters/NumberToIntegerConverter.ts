import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";
import { integerOf } from "./StringToIntegerConverter.ts";

export class NumberToIntegerConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (typeof from !== "number") throw new DatasourceError(`Cannot convert ${typeof from} to integer`);
    return integerOf(from);
  };
  reverseConvert = (to: Value): Value => to;
}
