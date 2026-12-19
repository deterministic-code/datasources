import type { Value, Cells } from "./Value.ts";
import { TypeConverter } from "./TypeConverter.ts";
import { DeterministicTypeMapper } from "../mappers/DeterministicTypeMapper.ts";
import type { RowTypeConverters } from "../IDriver.ts";

export class RowTypeConverter extends TypeConverter<Cells, Cells> {
  private lastKeys: string[] | undefined;
  private lastDestinations: string[] | undefined;
  private lastReverse = false;

  constructor(
    readonly converters: RowTypeConverters = {},
    readonly destinations: Record<string, string> = {},
  ) {
    super();
  }

  static from(converters: RowTypeConverters, columns: Record<string, string>): RowTypeConverter {
    const destinations: Record<string, string> = {};
    for (const [name, spec] of Object.entries(columns)) destinations[name] = RowTypeConverter.destinationType(spec);
    return new RowTypeConverter(converters, destinations);
  }

  static destinationType(spec: string): string {
    const name = new DeterministicTypeMapper().reverseMap(spec);
    return name || spec;
  }

  static sourceType(value: Value): string | undefined {
    if (typeof value === "boolean") return "boolean";
    if (typeof value === "number") return "number";
    if (typeof value === "string") return "string";
    if (typeof value === "bigint") return "bigint";
    if (value instanceof Date) return "Date";
    if (value instanceof Uint8Array) return "Uint8Array";
    return undefined;
  }

  convert = (from: Cells): Cells => this.apply(from, false);

  reverseConvert = (to: Cells): Cells => this.apply(to, true);

  private apply(row: Cells, reverse: boolean): Cells {
    const dests = this.destinationsFor(row, reverse);
    return Object.fromEntries(
      Object.entries(row).map(([name, value], index) => [name, this.cell(dests[index]!, value as Value)]),
    );
  }

  private cell(dest: string, value: Value): Value {
    const src = RowTypeConverter.sourceType(value);
    if (!src) return value;
    const sources = this.converters[src];
    if (!sources) return value;
    const converter = sources[dest];
    return converter ? converter.convert(value) : value;
  }

  private destinationsFor(row: Cells, reverse: boolean): string[] {
    const keys = Object.keys(row);
    if (
      this.lastKeys &&
      this.lastDestinations &&
      this.lastReverse === reverse &&
      this.lastKeys.length === keys.length &&
      this.lastKeys.every((key, index) => key === keys[index])
    )
      return this.lastDestinations;
    const bound = reverse ? this.reverseDestinations() : this.destinations;
    this.lastKeys = keys;
    this.lastReverse = reverse;
    this.lastDestinations = keys.map((key) => bound[key] ?? "");
    return this.lastDestinations;
  }

  private reverseDestinations(): Record<string, string> {
    const reverse: Record<string, string> = {};
    for (const [name, dest] of Object.entries(this.destinations)) reverse[name] = this.writeDestination(dest);
    return reverse;
  }

  private writeDestination(dest: string): string {
    const dests = Object.keys(this.converters[dest] ?? {}).filter(
      (write) => this.converters[write]?.[dest],
    );
    return dests.length === 1 ? dests[0]! : dest;
  }
}
