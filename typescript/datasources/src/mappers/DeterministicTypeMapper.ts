import type { IMapper } from "./IMapper.ts";

const forward: Record<string, string> = {
  boolean: "boolean",
  Boolean: "boolean",
  bool: "boolean",
  number: "integer",
  Number: "integer",
  bigint: "biginteger",
  BigInt: "biginteger",
  Date: "datetime",
  Uint8Array: "binary",
};

const reverse: Record<string, string> = {
  boolean: "boolean",
  smallinteger: "number",
  unsignedsmallinteger: "number",
  integer: "number",
  unsignedinteger: "number",
  biginteger: "number",
  unsignedbiginteger: "number",
  datetime: "Date",
  binary: "Uint8Array",
};

export class DeterministicTypeMapper implements IMapper<string, string> {
  map = (value: string): string => forward[value] ?? "";
  reverseMap = (value: string): string => reverse[value] ?? "";
}
