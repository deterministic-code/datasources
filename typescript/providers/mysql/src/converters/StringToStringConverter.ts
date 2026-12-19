import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";
import { mysqlStamp } from "./DateToStringConverter.ts";
import { stringToDecimalText } from "./decimalText.ts";

export class StringToStringConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (typeof from !== "string") throw new DatasourceError(`Cannot convert ${typeof from} to string`);
    if (/^\d{4}-\d{2}-\d{2}T/.test(from)) return mysqlStamp(new Date(from));
    return stringToDecimalText(from);
  };
  reverseConvert = (to: Value): Value => to;
}
