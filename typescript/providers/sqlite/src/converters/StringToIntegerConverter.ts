import { DatasourceError, TypeConverter, type Value } from "@deterministic-code/datasources";

export const integerOf = (number: number): number => {
  if (number !== Math.trunc(number)) throw new Error("is not a long");
  return number;
};

export const integerText = (text: string): number => integerOf(Number(text));

export class StringToIntegerConverter extends TypeConverter<Value, Value> {
  convert = (from: Value): Value => {
    if (typeof from !== "string") throw new DatasourceError(`Cannot convert ${typeof from} to integer`);
    return integerText(from);
  };
  reverseConvert = (to: Value): Value => to;
}
