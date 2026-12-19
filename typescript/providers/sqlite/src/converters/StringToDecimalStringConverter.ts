import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";
import { stringToDecimalText } from "./decimalText.ts";

export class StringToDecimalStringConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (typeof from !== "string") throw new DatasourceError(`Cannot convert ${typeof from} to string`);
    return stringToDecimalText(from);
  };
  reverseConvert = (to: Value): Value => to;
}
