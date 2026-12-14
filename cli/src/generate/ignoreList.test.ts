import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { DeterministicParser } from "@deterministic-code/deterministic-generators-common/parser";
import { describe, expect, it } from "vitest";
import { defaultDatasourceYaml } from "./defaultDatasourceYaml.ts";
import { ignoreListOf, parseIgnoreList } from "./ignoreList.ts";

const specYaml = `version: 1.0.0
types:
  - contact:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
  - note:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - title:
            type: string
  - note_tree:
      tags: [view_type, tree]
      inherits: note
      fields:
        - children:
            type: note_tree[]
            references: note.id
  - overlay:
      tags: [view_type]
      fields:
        - label:
            type: string
  - colors_map:
      tags: [view_type]
      inherits: dictionary
      fields:
        - key:
            type: string
        - value:
            type: string
`;

const specOf = async () =>
  DeterministicParser(
    memoryReader({
      "types.yaml": specYaml,
      "datasource.yaml": defaultDatasourceYaml,
    }),
  ).parse({});

describe("parseIgnoreList", () => {
  it("parses a value or a list and expands all", async () => {
    const spec = await specOf();
    const listed = parseIgnoreList("ignore-types:\n  - note: [datasource, services]\n  - contact: all\n", spec);
    expect([...listed.datasource].sort()).toEqual(["contact", "note", "note_tree"]);
    expect([...listed.services].sort()).toEqual(["contact", "note", "note_tree"]);
    expect(listed.types.has("contact")).toBe(true);
    expect(listed.schema.has("contact")).toBe(true);
    expect(listed.repositories.has("contact")).toBe(true);
    expect(listed.types.has("note")).toBe(false);
    expect(listed.repositories.has("note_tree")).toBe(false);
  });

  it("expands table ignores onto inheriting view types", async () => {
    const spec = await specOf();
    const listed = parseIgnoreList("ignore-types:\n  - note: repositories\n", spec);
    expect(listed.repositories.has("note")).toBe(true);
    expect(listed.repositories.has("note_tree")).toBe(true);
  });

  it("rejects an unknown type, unknown value, and a malformed file", async () => {
    const spec = await specOf();
    expect(() => parseIgnoreList("ignore-types:\n  - ghost: all\n", spec)).toThrow("unknown type 'ghost'");
    expect(() => parseIgnoreList("ignore-types:\n  - note: drop\n", spec)).toThrow("unknown value 'drop'");
    expect(() => parseIgnoreList("- note: all\n", spec)).toThrow("expected a mapping");
    expect(() => parseIgnoreList("ignore-types: {}\n", spec)).toThrow("ignore-types must be a list");
    expect(() => parseIgnoreList("ignore-types:\n  - note\n", spec)).toThrow("each entry must be one type name");
  });

  it("rejects types ignored while repositories is kept", async () => {
    const spec = await specOf();
    expect(() => parseIgnoreList("ignore-types:\n  - note: types\n", spec)).toThrow(
      "note: types ignored while repositories is kept",
    );
  });

  it("rejects schema ignored while repositories is kept", async () => {
    const spec = await specOf();
    expect(() => parseIgnoreList("ignore-types:\n  - note: schema\n", spec)).toThrow(
      "note: schema ignored while repositories is kept",
    );
  });

  it("ignores schema when repositories is ignored", async () => {
    const spec = await specOf();
    const listed = parseIgnoreList("ignore-types:\n  - note: repositories\n", spec);
    expect(listed.repositories.has("note")).toBe(true);
    expect(listed.schema.has("note")).toBe(true);
    expect(listed.schema.has("note_tree")).toBe(true);
  });

  it("treats a null document and a missing ignore-types key as empty", async () => {
    const spec = await specOf();
    expect(parseIgnoreList("", spec).types.size).toBe(0);
    expect(parseIgnoreList("version: 1\n", spec).repositories.size).toBe(0);
  });

  it("rejects a non-string ignore value", async () => {
    const spec = await specOf();
    expect(() => parseIgnoreList("ignore-types:\n  - note: { all: true }\n", spec)).toThrow(
      "note must be a value or a list",
    );
    expect(() => parseIgnoreList("ignore-types:\n  - note: [1]\n", spec)).toThrow("non-string value");
  });

  it("rejects a kept type whose composite reference target is ignored", () => {
    const field = (name: string, references?: string | string[]) => ({
      name,
      type: "integer",
      kind: "primitive" as const,
      base: "integer",
      isArray: false,
      isNullable: false,
      ...(references === undefined ? {} : { references }),
    });
    const named = (name: string, fields: ReturnType<typeof field>[]) => ({
      name,
      tags: ["datasource_type"],
      kind: "inherit" as const,
      fields,
    });
    const spec = {
      types: [
        named("gender", [field("id")]),
        named("org", [field("id")]),
        named("contact", [
          field("id"),
          field("keys", ["org.id", "org.id"]),
          field("leading", [".id", "org.id"]),
          field("pair", ["org", "id"]),
          field("empty", [""]),
          field("blank", ""),
          field("direct", "org.id"),
          field("dotstr", ".id"),
          field("bad", "gender.id"),
        ]),
      ],
      expandedTypes: [],
      datasource: [],
      datasourceSeeds: new Map(),
      services: { generics: [], customs: [] },
      routes: { candidates: [], customs: [], nested: [], childrenOnly: new Set(), datasource: [] },
    };
    expect(() => parseIgnoreList("ignore-types:\n  - gender: datasource\n", spec)).toThrow(
      "contact foreign key to ignored table gender",
    );
  });

  it("returns empty sets when the file is missing", async () => {
    const spec = await specOf();
    const listed = await ignoreListOf(
      memoryReader({
        "types.yaml": specYaml,
        "datasource.yaml": defaultDatasourceYaml,
      }),
      spec,
    );
    expect(listed.types.size).toBe(0);
    expect(listed.repositories.size).toBe(0);
  });
});
