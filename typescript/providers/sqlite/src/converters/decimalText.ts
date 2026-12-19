import type { Value } from "@deterministic-code/datasources";

export const decimalText = (text: string): string => {
  const negative = text.startsWith("-");
  const body = negative ? text.slice(1) : text;
  const [whole, frac = ""] = body.split(".");
  const trimmedFrac = frac.replace(/0+$/, "");
  const trimmedWhole = whole.replace(/^0+(?=\d)/, "");
  const digits = trimmedFrac ? `${trimmedWhole}.${trimmedFrac}` : trimmedWhole;
  if (digits === "0") return "0";
  return negative ? `-${digits}` : digits;
};

export const numberToDecimalText = (from: number): string => {
  const text = String(from);
  return /e/i.test(text) ? text : decimalText(text);
};

export const stringToDecimalText = (from: string): string =>
  /^-?\d+(\.\d+)?$/.test(from) ? decimalText(from) : from;

export const canonicalDecimal = (from: Value): Value => {
  if (typeof from === "number") {
    if (!Number.isFinite(from)) return from;
    return numberToDecimalText(from);
  }
  if (typeof from === "bigint") return decimalText(from.toString());
  if (typeof from === "string") return stringToDecimalText(from);
  return from;
};
