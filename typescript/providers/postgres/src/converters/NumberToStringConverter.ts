import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";
import { numberToDecimalText } from "./decimalText.ts";

export class NumberToStringConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (typeof from !== "number") throw new DatasourceError(`Cannot convert ${typeof from} to string`);
    if (!Number.isFinite(from)) throw new DatasourceError(`Cannot convert ${typeof from} to string`);
    return numberToDecimalText(from);
  };
  reverseConvert = (to: Value): Value => to;
}
