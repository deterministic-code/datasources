import { describe, expect, it } from "vitest";
import { RowTypeConverter } from "@deterministic-code/datasources";
import { SqliteDriver } from "../SqliteDriver.ts";
import { reverse, SqliteRowTypeConverters } from "./SqliteRowTypeConverters.ts";
import { canonicalDecimal } from "./decimalText.ts";
import { NumberToBooleanConverter } from "./NumberToBooleanConverter.ts";
import { NumberToIntegerConverter } from "./NumberToIntegerConverter.ts";
import { integerText, StringToIntegerConverter } from "./StringToIntegerConverter.ts";
import { StringToNumberConverter } from "./StringToNumberConverter.ts";
import { NumberToStringConverter } from "./NumberToStringConverter.ts";
import { BinaryToStringConverter } from "./BinaryToStringConverter.ts";
import { BooleanToNumberConverter } from "./BooleanToNumberConverter.ts";
import { DateToStringConverter } from "./DateToStringConverter.ts";
import { StringToDateConverter } from "./StringToDateConverter.ts";
import { StringToDecimalStringConverter } from "./StringToDecimalStringConverter.ts";
import { StringToBinaryConverter } from "./StringToBinaryConverter.ts";

describe("SqliteRowTypeConverters", () => {
  it("registers default types", () => {
    expect(Object.keys(new SqliteDriver().rowTypeConverters)).toEqual(Object.keys(SqliteRowTypeConverters));
  });

  it("converts mapping-cell driver cells", () => {
    const opened = new Date("2020-01-02T03:04:05.000Z");
    const token = "550e8400-e29b-41d4-a716-446655440000";
    const converter = RowTypeConverter.from(SqliteRowTypeConverters, {
      textToDecimal: "decimal",
      textToDatetime: "datetime",
      intToFloat: "float",
      intToBoolean: "boolean",
      floatToFloat: "float",
      floatToDecimal: "decimal",
      decimalToFloat: "float",
      decimalToDecimal: "decimal",
      datetimeToDatetime: "datetime",
      guidToGuid: "uuid",
      binaryToGuid: "uuid",
      textToBinary: "binary",
      boolToBoolean: "boolean",
    });
    expect(
      converter.convert({
        textToDecimal: "10.50",
        textToDatetime: "2020-01-02T03:04:05.000Z",
        intToFloat: 10,
        floatToFloat: 10.9,
        floatToDecimal: 10.5,
        decimalToFloat: 1.23456789012346,
        decimalToDecimal: "10.50000000000000",
        datetimeToDatetime: opened,
        intToBoolean: 1,
        guidToGuid: token,
      }),
    ).toEqual({
      textToDecimal: "10.5",
      textToDatetime: opened,
      intToFloat: 10,
      floatToFloat: 10.9,
      floatToDecimal: "10.5",
      decimalToFloat: 1.23456789012346,
      decimalToDecimal: "10.5",
      datetimeToDatetime: opened,
      intToBoolean: true,
      guidToGuid: token,
    });
    expect(converter.convert({ decimalToFloat: "1.23456789012346" })).toEqual({
      decimalToFloat: 1.23456789012346,
    });
    const tokenBytes = "550e8400-e29b-41d4-a716-446655440000";
    const stamp = new Uint8Array([1]);
    expect(
      converter.convert({ binaryToGuid: Uint8Array.from(Buffer.from(tokenBytes.replaceAll("-", ""), "hex")) }),
    ).toEqual({
      binaryToGuid: tokenBytes,
    });
    expect(converter.convert({ binaryToGuid: Uint8Array.from(Buffer.from(tokenBytes, "utf8")) })).toEqual({
      binaryToGuid: tokenBytes,
    });
    expect(converter.convert({ binaryToGuid: stamp })).toEqual({ binaryToGuid: stamp });
    expect(converter.convert({ textToBinary: "AQIDBA==" })).toEqual({
      textToBinary: new Uint8Array([1, 2, 3, 4]),
    });
    expect(converter.convert({ textToBinary: "\u0001\u0002\u0003\u0004" })).toEqual({
      textToBinary: new Uint8Array([1, 2, 3, 4]),
    });
    expect(
      converter.reverseConvert({
        textToBinary: stamp,
        binaryToGuid: Uint8Array.from(Buffer.from(tokenBytes.replaceAll("-", ""), "hex")),
      }),
    ).toEqual({
      textToBinary: stamp,
      binaryToGuid: tokenBytes,
    });
    expect(converter.reverseConvert({ intToBoolean: true, boolToBoolean: false })).toEqual({
      intToBoolean: 1,
      boolToBoolean: 0,
    });
    expect(
      converter.reverseConvert({
        datetimeToDatetime: opened,
        decimalToDecimal: "10.50",
      }),
    ).toEqual({
      datetimeToDatetime: "2020-01-02T03:04:05.000Z",
      decimalToDecimal: "10.5",
    });
  });

  it("canonicalizes decimal cells", () => {
    expect(canonicalDecimal(1n)).toBe("1");
    expect(canonicalDecimal(0)).toBe("0");
    expect(canonicalDecimal("0.00")).toBe("0");
    expect(canonicalDecimal(1e-7)).toBe("1e-7");
    expect(canonicalDecimal("-0.10")).toBe("-0.1");
    expect(canonicalDecimal("nope")).toBe("nope");
    expect(canonicalDecimal(Number.POSITIVE_INFINITY)).toBe(Number.POSITIVE_INFINITY);
    expect(canonicalDecimal(true)).toBe(true);
  });

  it("throws on the wrong discriminant", () => {
    expect(() => new NumberToBooleanConverter().convert("1")).toThrow(/boolean/);
    expect(() => new NumberToIntegerConverter().convert("1")).toThrow(/integer/);
    expect(() => new NumberToIntegerConverter().convert(1.5)).toThrow(/is not a long/);
    expect(new StringToIntegerConverter().convert("10")).toBe(10);
    expect(integerText("10")).toBe(10);
    expect(() => new StringToIntegerConverter().convert(1)).toThrow(/integer/);
    expect(() => new StringToNumberConverter().convert(1)).toThrow(/number/);
    expect(() => new StringToNumberConverter().convert("")).toThrow(/number/);
    expect(() => new StringToNumberConverter().convert("nope")).toThrow(/number/);
    expect(() => new NumberToStringConverter().convert("1")).toThrow(/string/);
    expect(() => new NumberToStringConverter().convert(Number.NaN)).toThrow(/string/);
    expect(() => new BinaryToStringConverter().convert("x")).toThrow(/string/);
    expect(() => new StringToBinaryConverter().convert(1)).toThrow(/Uint8Array/);
    expect(() => new BooleanToNumberConverter().convert(1)).toThrow(/number/);
    expect(() => new DateToStringConverter().convert("x")).toThrow(/string/);
    expect(() => new DateToStringConverter().convert(new Date(Number.NaN))).toThrow(/string/);
    expect(() => new StringToDateConverter().convert(1)).toThrow(/Date/);
    expect(() => new StringToDecimalStringConverter().convert(1)).toThrow(/string/);
    expect(new StringToNumberConverter().reverseConvert(7)).toBe(7);
  });

  it("reverseConvert is unused identity", () => {
    expect(new StringToNumberConverter().reverseConvert(7)).toBe(7);
    for (const dests of Object.values(SqliteRowTypeConverters)) {
      for (const converter of Object.values(dests)) {
        expect(converter.reverseConvert(7)).toBe(7);
      }
    }
  });

  it("reverses booleans, dates, and bytes", () => {
    const when = new Date("2024-01-02T00:00:00.000Z");
    expect(reverse(true)).toBe(1);
    expect(reverse(false)).toBe(0);
    expect(reverse(when)).toBe(when.toISOString());
    expect(reverse(new Uint8Array([1, 2]))).toEqual(new Uint8Array([1, 2]));
    expect(reverse("a")).toBe("a");
  });
});
