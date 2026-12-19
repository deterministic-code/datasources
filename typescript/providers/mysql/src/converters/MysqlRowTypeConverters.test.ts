import { describe, expect, it } from "vitest";
import { RowTypeConverter } from "@deterministic-code/datasources";
import { MysqlDriver } from "../MysqlDriver.ts";
import { reverse, MysqlRowTypeConverters } from "./MysqlRowTypeConverters.ts";

describe("MysqlRowTypeConverters", () => {
  it("registers default types", () => {
    expect(Object.keys(new MysqlDriver().rowTypeConverters)).toEqual(Object.keys(MysqlRowTypeConverters));
  });


  it("converts mapping-cell driver cells", () => {
    const opened = new Date("2020-01-02T03:04:05.000Z");
    const blob = new Uint8Array([1, 2, 3, 4]);
    const latin1 = Buffer.from(blob).toString("latin1");
    const converter = RowTypeConverter.from(MysqlRowTypeConverters, {
      textToDecimal: "decimal",
      textToDatetime: "datetime",
      textToBinary: "binary",
      intToFloat: "float",
      intToBoolean: "boolean",
      floatToFloat: "float",
      floatToDecimal: "decimal",
      decimalToFloat: "float",
      decimalToDecimal: "decimal",
      datetimeToDatetime: "datetime",
      binaryToGuid: "uuid",
      boolToBoolean: "boolean",
    });
    expect(
      converter.convert({
        textToDecimal: "10.50",
        textToDatetime: "2020-01-02T03:04:05.000Z",
        textToBinary: latin1,
        intToFloat: 10,
        floatToFloat: 10.9,
        floatToDecimal: 10.5,
        decimalToFloat: 1.23456789012346,
        decimalToDecimal: "10.50000000000000",
        datetimeToDatetime: opened,
        intToBoolean: 1,
      }),
    ).toEqual({
      textToDecimal: "10.5",
      textToDatetime: opened,
      textToBinary: blob,
      intToFloat: 10,
      floatToFloat: 10.9,
      floatToDecimal: "10.5",
      decimalToFloat: 1.23456789012346,
      decimalToDecimal: "10.5",
      datetimeToDatetime: opened,
      intToBoolean: true,
    });
    expect(converter.convert({ decimalToFloat: "1.23456789012346" })).toEqual({
      decimalToFloat: 1.23456789012346,
    });
    const token = "550e8400-e29b-41d4-a716-446655440000";
    const stamp = new Uint8Array([1]);
    expect(
      converter.convert({ binaryToGuid: Uint8Array.from(Buffer.from(token.replaceAll("-", ""), "hex")) }),
    ).toEqual({ binaryToGuid: token });
    expect(converter.convert({ binaryToGuid: Uint8Array.from(Buffer.from(token, "utf8")) })).toEqual({
      binaryToGuid: token,
    });
    expect(converter.convert({ binaryToGuid: stamp })).toEqual({ binaryToGuid: stamp });
    expect(
      converter.reverseConvert({
        textToBinary: stamp,
        binaryToGuid: Uint8Array.from(Buffer.from(token.replaceAll("-", ""), "hex")),
      }),
    ).toEqual({
      textToBinary: stamp,
      binaryToGuid: token,
    });
    expect(converter.reverseConvert({ intToBoolean: true, boolToBoolean: false })).toEqual({
      intToBoolean: 1,
      boolToBoolean: 0,
    });
    expect(
      converter.reverseConvert({
        textToBinary: blob,
        datetimeToDatetime: opened,
        decimalToDecimal: "10.50",
        floatToDecimal: 10.5,
      }),
    ).toEqual({
      textToBinary: blob,
      datetimeToDatetime: "2020-01-02 03:04:05.000",
      decimalToDecimal: "10.5",
      floatToDecimal: "10.5",
    });
  });

  it("reverses booleans, dates, and bytes", () => {
    const when = new Date("2024-01-02T00:00:00.000Z");
    expect(reverse(true)).toBe(1);
    expect(reverse(false)).toBe(0);
    expect(reverse(when)).toBe(when.toISOString().replace("T", " ").replace("Z", ""));
    expect(reverse(new Uint8Array([1, 2]))).toEqual(new Uint8Array([1, 2]));
    expect(reverse("a")).toBe("a");
    expect(reverse("2024-01-02T00:00:00Z")).toBe("2024-01-02T00:00:00Z");
  });
});
