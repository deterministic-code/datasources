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
  smallinteger: "integer",
  unsignedsmallinteger: "integer",
  integer: "integer",
  unsignedinteger: "integer",
  biginteger: "integer",
  unsignedbiginteger: "integer",
  datetime: "Date",
  binary: "Uint8Array",
  uuid: "string",
  decimal: "string",
  float: "number",
};

export class DeterministicTypeMapper implements IMapper<string, string> {
  map = (value: string): string => forward[value] ?? "";
  reverseMap = (value: string): string => reverse[value] ?? "";
}
