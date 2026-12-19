import { describe, expect, it } from "vitest";
import { RowTypeConverter } from "@deterministic-code/datasources";
import { SqliteDriver } from "../SqliteDriver.ts";
import { reverse, SqliteRowTypeConverters } from "./SqliteRowTypeConverters.ts";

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
    expect(converter.convert({ binaryToGuid: Buffer.from(tokenBytes, "utf8") })).toEqual({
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

  it("reverses booleans, dates, and bytes", () => {
    const when = new Date("2024-01-02T00:00:00.000Z");
    expect(reverse(true)).toBe(1);
    expect(reverse(false)).toBe(0);
    expect(reverse(when)).toBe(when.toISOString());
    expect(reverse(new Uint8Array([1, 2]))).toEqual(new Uint8Array([1, 2]));
    expect(reverse("a")).toBe("a");
  });
});
