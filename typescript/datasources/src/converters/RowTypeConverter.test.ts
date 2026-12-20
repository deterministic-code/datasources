import { describe, expect, it } from "vitest";
import type { Value } from "./Value.ts";
import { TypeConverter } from "./TypeConverter.ts";
import { MetaDataRowTypeConverter } from "./MetaDataRowTypeConverter.ts";
import { RowTypeConverter } from "./RowTypeConverter.ts";
import { Schema } from "../Schema.ts";

class OnlyOne extends TypeConverter<Value, Value> {
  convert = (value: Value): Value => value === 1;
  reverseConvert = (value: Value): Value => value;
}

describe("MetaDataRowTypeConverter", () => {
  it("convert and reverseConvert round trip", () => {
    const converter = new MetaDataRowTypeConverter();
    const item = converter.convert({ id: 7, username: "ada" });
    const row = converter.reverseConvert(item);
    expect(item).toEqual({ id: 7, username: "ada" });
    expect(row).toEqual({ id: 7, username: "ada" });
  });

  it("lets field converters override", () => {
    const converter = new MetaDataRowTypeConverter({ flag: new OnlyOne() });
    const dest = converter.convert({ flag: 1, name: "a" });
    expect(dest.flag).toBe(true);
    expect(dest.name).toBe("a");
    expect(converter.reverseConvert(dest).flag).toBe(true);
  });

  it("can construct a typed destination", () => {
    const converter = new MetaDataRowTypeConverter({ flag: new OnlyOne() });
    class Item {
      flag = false;
    }
    expect(converter.convert({ flag: 1 }, Item)).toBeInstanceOf(Item);
  });

  it("does not coerce text onto a number property", () => {
    class Item {
      n = 0;
      code = "";
    }
    const converter = new MetaDataRowTypeConverter<Item>();
    expect(converter.convert({ n: "007", code: "007" }, Item)).toMatchObject({ n: "007", code: "007" });
    expect(converter.convert({ n: "+5", code: "+5" }, Item)).toMatchObject({ n: "+5", code: "+5" });
    expect(converter.convert({ n: "x" }, Item).n).toBe("x");
    expect(converter.convert({ n: "" }, Item).n).toBe("");
  });

  it("does not coerce a number onto a boolean property", () => {
    class Item {
      flag = false;
    }
    const converter = new MetaDataRowTypeConverter<Item>();
    expect(converter.convert({ flag: 1 }, Item).flag).toBe(1);
    expect(converter.convert({ flag: 0 }, Item).flag).toBe(0);
    expect(converter.convert({ flag: "true" }, Item).flag).toBe("true");
    expect(converter.convert({ flag: "false" }, Item).flag).toBe("false");
    expect(converter.convert({ flag: "maybe" }, Item).flag).toBe("maybe");
  });

  it("keeps a null in a string field", () => {
    class Item {
      name = "";
    }
    const converter = new MetaDataRowTypeConverter<Item>();
    expect(converter.convert({ name: null }, Item).name).toBeNull();
  });

  it("skips nested objects unless the schema lists the field", () => {
    class Item {
      Type: { Id?: number } = { Id: 0 };
      name = "";
    }
    const skip = new MetaDataRowTypeConverter<Item>();
    skip.schema = new Schema({ name: { type: "string", nullable: false, hasDefault: false } });
    expect(skip.convert({ Type: 4, name: "ada" }, Item).Type).toEqual({ Id: 0 });
    const listed = new MetaDataRowTypeConverter<Item>();
    listed.schema = new Schema({ Type: { type: "integer", nullable: false, hasDefault: false } });
    expect(listed.convert({ Type: 4 }, Item).Type).toBe(4);
  });

  it("assigns Date and Uint8Array onto constructed defaults", () => {
    class Item {
      created = new Date(0);
      version = new Uint8Array();
    }
    const converter = new MetaDataRowTypeConverter<Item>();
    const opened = new Date("2001-01-01T00:00:00.000Z");
    const stamp = new Uint8Array([1]);
    const dest = converter.convert({ created: opened, version: stamp }, Item);
    expect(dest.created).toEqual(opened);
    expect([...dest.version]).toEqual([1]);
  });

  it("copies a reference id onto the nested object", () => {
    class Item {
      Type: { Id?: number; id?: number } = { Id: 0 };
    }
    const converter = new MetaDataRowTypeConverter<Item>();
    converter.references.add("Type");
    converter.ids = ["Id"];
    const nested = converter.convert({ Type: 4 }, Item);
    expect(nested.Type).toEqual({ Id: 4 });
    class Bare {
      Type = 0;
    }
    const bare = new MetaDataRowTypeConverter<Bare>();
    bare.references.add("Type");
    expect(bare.convert({ Type: 4 }, Bare).Type).toEqual({ id: 4 });
    expect(converter.reverseConvert(Object.assign(new Item(), { Type: { Name: "x" } })).Type).toBeUndefined();
    expect(converter.reverseConvert(Object.assign(new Item(), { Type: { Id: 3 } })).Type).toBe(3);
    expect(converter.reverseConvert(Object.assign(new Item(), { Type: { id: 5 } })).Type).toBe(5);
    expect(converter.reverseConvert(Object.assign(new Item(), { Type: 9 as never })).Type).toBe(9);
    expect(converter.reverseConvert(Object.assign(new Item(), { Type: undefined as never })).Type).toBeUndefined();
    class Dated {
      created = new Date(0);
      blob = new Uint8Array();
    }
    const dated = new MetaDataRowTypeConverter<Dated>();
    const created = new Date("2024-01-15T10:00:00.000Z");
    const blob = new Uint8Array([1, 2]);
    expect(dated.reverseConvert(Object.assign(new Dated(), { created, blob }))).toEqual({ created, blob });
    class Flip extends TypeConverter<Value, Value> {
      convert = (value: Value): Value => value;
      reverseConvert = (): Value => 7;
    }
    const flagged = new MetaDataRowTypeConverter<Item>({ Type: new Flip() });
    flagged.references.add("Type");
    expect(flagged.reverseConvert(Object.assign(new Item(), { Type: { Id: 1 } })).Type).toBe(7);
  });
});

describe("RowTypeConverter", () => {
  it("renames named columns without converting an empty catalog", () => {
    const empty = new RowTypeConverter();
    const row = { id: 1 };
    expect(empty.convertNamed(row, ["id"], true)).toBe(row);
    expect(empty.convertNamed({ id: 1 }, ["Id"], false)).toEqual({ Id: 1 });
    const flag = new OnlyOne();
    const converter = RowTypeConverter.from({ number: { boolean: flag } }, { on: "boolean" });
    expect(converter.convertNamed({ on: 1 }, ["on"], false)).toEqual({ on: true });
  });

  it("converts named columns and leaves the rest", () => {
    const flag = new OnlyOne();
    const converter = RowTypeConverter.from({ number: { boolean: flag } }, { on: "boolean", missing: "nope" });
    expect(converter.convert({ on: 1, name: "a" })).toEqual({ on: true, name: "a" });
    expect(converter.convert({ on: 1, name: "a" })).toEqual({ on: true, name: "a" });
    expect(converter.convert({ on: null as never })).toEqual({ on: null });
    expect(RowTypeConverter.from({}, { on: "boolean" }).convert({ on: 1 })).toEqual({ on: 1 });
    expect(converter.reverseConvert({ on: true, name: "a" })).toEqual({ on: true, name: "a" });
    const ages = RowTypeConverter.from({ number: { integer: flag } }, { age: "unsignedinteger" });
    expect(ages.convert({ age: 1 })).toEqual({ age: true });
    expect(RowTypeConverter.sourceType(1n)).toBe("bigint");
    expect(RowTypeConverter.sourceType(new Date(0))).toBe("Date");
    expect(RowTypeConverter.sourceType(new Uint8Array([1]))).toBe("Uint8Array");
    expect(RowTypeConverter.sourceType(null as never)).toBeUndefined();
    expect(RowTypeConverter.from({ string: { Date: flag } }, { name: "string" }).convert({ name: "a" })).toEqual({
      name: "a",
    });
  });

  it("converts a join alias using the property destination", () => {
    class TextToDate extends TypeConverter<Value, Value> {
      convert = (value: Value): Value => (typeof value === "string" ? new Date(value) : value);
      reverseConvert = (value: Value): Value => value;
    }
    const converter = RowTypeConverter.from({ string: { Date: new TextToDate() } }, { created: "Date" });
    const converted = converter.convert({
      created: "2020-01-02T03:04:05.000Z",
      Addresscreated: "2020-01-02T03:04:05.000Z",
      contactId: "1",
    });
    expect(converted.created).toEqual(new Date("2020-01-02T03:04:05.000Z"));
    expect(converted.Addresscreated).toEqual(new Date("2020-01-02T03:04:05.000Z"));
    expect(converted.contactId).toBe("1");
  });

  it("reverseConvert uses the unique catalog destination", () => {
    class BoolToNumber extends TypeConverter<Value, Value> {
      convert = (value: Value): Value => {
        if (typeof value !== "boolean") throw new Error("Cannot convert to number");
        return value ? 1 : 0;
      };
      reverseConvert = (value: Value): Value => value;
    }
    const flag = new BoolToNumber();
    const converter = RowTypeConverter.from(
      { boolean: { number: flag }, number: { boolean: flag } },
      { on: "boolean" },
    );
    expect(converter.reverseConvert({ on: true })).toEqual({ on: 1 });
    const several = RowTypeConverter.from(
      { boolean: { number: flag, string: flag } },
      { on: "boolean" },
    );
    expect(several.reverseConvert({ on: true })).toEqual({ on: true });
  });
});
