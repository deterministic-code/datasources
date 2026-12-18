import type { Value, Cells } from "./Value.ts";
import { TypeConverter } from "./TypeConverter.ts";
import { DeterministicTypeMapper } from "../mappers/DeterministicTypeMapper.ts";

export class RowTypeConverter extends TypeConverter<Cells, Cells> {
  private lastKeys: string[] | undefined;
  private lastConverters: (TypeConverter<Value, Value> | undefined)[] | undefined;

  constructor(readonly fields: Record<string, TypeConverter<Value, Value>>) {
    super();
  }

  static from(
    converters: Record<string, TypeConverter<Value, Value>>,
    columns: Record<string, string>,
  ): RowTypeConverter {
    const mapper = new DeterministicTypeMapper();
    const fields: Record<string, TypeConverter<Value, Value>> = {};
    for (const [name, type] of Object.entries(columns)) {
      const mapped = mapper.map(type);
      const converter = converters[mapped || type];
      if (converter) fields[name] = converter;
    }
    return new RowTypeConverter(fields);
  }

  convert = (from: Cells): Cells => this.apply(from, false);

  reverseConvert = (to: Cells): Cells => this.apply(to, true);

  private apply(row: Cells, reverse: boolean): Cells {
    const keys = Object.keys(row);
    const converters = this.convertersFor(keys);
    return Object.fromEntries(
      keys.map((name, index) => {
        const converter = converters[index];
        const value = row[name] as Value;
        return [name, converter ? (reverse ? converter.reverseConvert(value) : converter.convert(value)) : value];
      }),
    );
  }

  private convertersFor(keys: string[]): (TypeConverter<Value, Value> | undefined)[] {
    if (
      this.lastKeys &&
      this.lastConverters &&
      this.lastKeys.length === keys.length &&
      this.lastKeys.every((key, index) => key === keys[index])
    )
      return this.lastConverters;
    this.lastKeys = keys;
    this.lastConverters = keys.map((key) => this.fields[key]);
    return this.lastConverters;
  }
}
