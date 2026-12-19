import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";

export class DateToStringConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (!(from instanceof Date) || Number.isNaN(from.getTime()))
      throw new DatasourceError(`Cannot convert ${typeof from} to string`);
    return from.toISOString();
  };
  reverseConvert = (to: Value): Value => to;
}
