import type { Value } from "../converters/Value.ts";
import type { IExpression } from "./IExpression.ts";
import { brand } from "./brand.ts";

export class Literal implements IExpression {
  readonly value: Value;
  readonly inline?: true;

  constructor(value: Value, inline = false) {
    this.value = value;
    if (inline) this.inline = true;
  }
}

brand(Literal);
