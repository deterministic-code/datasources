import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";

export const mysqlStamp = (date: Date): string =>
  date.toISOString().replace("T", " ").replace("Z", "");

export class DateToStringConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (!(from instanceof Date) || Number.isNaN(from.getTime()))
      throw new DatasourceError(`Cannot convert ${typeof from} to string`);
    return mysqlStamp(from);
  };
  reverseConvert = (to: Value): Value => to;
}
