import type { Scalar } from "./Scalar.ts";

export interface Field {
  name: string;
  value: Scalar;
  inline?: true;
}
