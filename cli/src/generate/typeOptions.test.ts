import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { DeterministicParser } from "@deterministic-code/deterministic-generators-common/parser";
import { describe, expect, it } from "vitest";
import { nodeFs } from "../io.ts";
import { csharpRepositoryGenerators } from "./CSharpRepositoryGenerators.ts";
import { rustRepositoryGenerators } from "./RustRepositoryGenerators.ts";
import { typescriptRepositoryGenerators } from "./TypeScriptRepositoryGenerators.ts";
import { defaultDatasourceYaml } from "./defaultDatasourceYaml.ts";
import { loadSpec } from "./loadSpec.ts";
import { planRepositories } from "./RepositoryPlan.ts";
import { cacheLiteral, cacheRowsOf } from "./cacheLookup.ts";
import { parseTypeOptions, typeOptionsOf } from "./typeOptions.ts";

const types = `version: 1.0.0
types:
  - gender:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
      options:
        - readonly_lookup: true
        - cache_lookup: true
  - phone_type:
      tags: [datasource_type, readonly_lookup]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
`;

const seeds = `version: 1.0.0
seeds:
  - gender:
      - id1:
          name: Male
      - id2:
          name: Female
`;

const files = (): Record<string, string> => ({
  "types.yaml": types,
  "datasource.yaml": defaultDatasourceYaml,
  "datasource_seeds.yaml": seeds,
});

const textOf = (entries: { kind: string; filename: string; contents?: string }[], filename: string): string => {
  const entry = entries.find((item) => item.filename.endsWith(filename));
  if (entry === undefined || entry.kind !== "content" || entry.contents === undefined) throw new Error(`missing ${filename}`);
  return entry.contents;
};

describe("type options", () => {
  it("parses readonly_lookup and cache_lookup", () => {
    const opts = parseTypeOptions(types);
    expect(opts.get("gender")).toEqual({ readonlyLookup: true, cacheLookup: true });
    expect(opts.has("phone_type")).toBe(false);
  });

  it("skips types that are not a list of named maps", () => {
    expect(parseTypeOptions("version: 1.0.0\n").size).toBe(0);
    expect(
      parseTypeOptions(`version: 1.0.0
types:
  - null
  - {}
  - gender: true
`).size,
    ).toBe(0);
  });

  it("rejects a non-list options value", () => {
    expect(() =>
      parseTypeOptions(`version: 1.0.0
types:
  - gender:
      tags: [datasource_type]
      fields: []
      options: true
`),
    ).toThrow("options must be a list");
  });

  it("rejects a non-map option", () => {
    expect(() =>
      parseTypeOptions(`version: 1.0.0
types:
  - gender:
      tags: [datasource_type]
      fields: []
      options:
        - true
`),
    ).toThrow("option must be a map");
  });

  it("rejects an option with more than one name", () => {
    expect(() =>
      parseTypeOptions(`version: 1.0.0
types:
  - gender:
      tags: [datasource_type]
      fields: []
      options:
        - readonly_lookup: true
          cache_lookup: true
`),
    ).toThrow("option must have one name");
  });

  it("rejects a non-boolean option value", () => {
    expect(() =>
      parseTypeOptions(`version: 1.0.0
types:
  - gender:
      tags: [datasource_type]
      fields: []
      options:
        - readonly_lookup: yes
`),
    ).toThrow("option readonly_lookup must be boolean");
  });

  it("rejects an unknown option name", () => {
    expect(() =>
      parseTypeOptions(`version: 1.0.0
types:
  - gender:
      tags: [datasource_type]
      fields: []
      options:
        - mystery: true
`),
    ).toThrow("unknown option 'mystery'");
  });

  it("emits null, datetime, and binary cache literals", () => {
    expect(cacheLiteral("csharp", "string", null)).toBe("null");
    expect(cacheLiteral("rust", "string", undefined)).toBe("None");
    expect(cacheLiteral("csharp", "datetime", "2020-01-01T00:00:00Z")).toContain("DateTime.Parse");
    expect(cacheLiteral("rust", "datetime", "2020-01-01T00:00:00Z", true)).toContain("parse_from_rfc3339");
    expect(cacheLiteral("typescript", "datetime", "2020-01-01T00:00:00Z")).toBe('new Date("2020-01-01T00:00:00Z")');
    expect(cacheLiteral("csharp", "binary", [1, 2])).toBe("new byte[] { 1, 2 }");
    expect(cacheLiteral("rust", "binary", [1, 2], true)).toBe("Some(vec![1, 2])");
    expect(cacheLiteral("typescript", "binary", [1, 2])).toBe('"AQI="');
    expect(cacheLiteral("typescript", "binary", "x")).toBe('""');
    expect(cacheLiteral("csharp", "uuid", "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")).toContain("Guid");
    expect(cacheLiteral("rust", "uuid", "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa", true)).toContain("Uuid::parse_str");
    expect(cacheLiteral("typescript", "uuid", "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")).toBe(
      '"aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"',
    );
    expect(cacheLiteral("csharp", "boolean", true)).toBe("true");
    expect(cacheLiteral("csharp", "boolean", "true")).toBe("true");
    expect(cacheLiteral("csharp", "boolean", false)).toBe("false");
    expect(cacheLiteral("rust", "integer", 3, true)).toBe("Some(3)");
    expect(cacheLiteral("rust", "biginteger", 4)).toBe("4");
    expect(cacheLiteral("rust", "float", 1.5)).toBe("1.5");
    expect(cacheLiteral("rust", "decimal", 2.5)).toBe("2.5");
    expect(cacheLiteral("rust", "string", "Male", true)).toBe('Some("Male".into())');
  });

  it("treats the readonly_lookup option as the existing tag", async () => {
    const spec = await DeterministicParser(memoryReader(files())).parse({});
    const options = parseTypeOptions(types);
    const models = planRepositories(spec, "csharp", {}, options);
    expect(models.find((model) => model.specName === "gender")?.readonly).toBe(true);
    expect(models.find((model) => model.specName === "phone_type")?.readonly).toBe(true);
  });

  it("plans cache rows from seeds", async () => {
    const spec = await DeterministicParser(memoryReader(files())).parse({});
    const model = planRepositories(spec, "csharp", {}, parseTypeOptions(types)).find((item) => item.specName === "gender");
    expect(model?.cacheRows).toEqual([
      expect.arrayContaining([
        expect.objectContaining({ field: "id", type: "integer", value: 1 }),
        expect.objectContaining({ field: "name", type: "string", value: "Male" }),
      ]),
      expect.arrayContaining([
        expect.objectContaining({ field: "id", value: 2 }),
        expect.objectContaining({ field: "name", value: "Female" }),
      ]),
    ]);
    expect(model?.cacheRows?.[0]?.some((cell) => cell.field === "created")).toBe(false);
    expect(model?.cacheRows?.[0]?.some((cell) => cell.field === "version")).toBe(false);
  });

  it("fails cache_lookup without readonly", async () => {
    const yaml = `version: 1.0.0
types:
  - gender:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
      options:
        - cache_lookup: true
`;
    const spec = await DeterministicParser(
      memoryReader({
        "types.yaml": yaml,
        "datasource.yaml": defaultDatasourceYaml,
        "datasource_seeds.yaml": seeds,
      }),
    ).parse({});
    expect(() => planRepositories(spec, "csharp", {}, parseTypeOptions(yaml))).toThrow("cache_lookup requires readonly_lookup");
  });

  it("fails cache_lookup without seeds", async () => {
    const spec = await DeterministicParser(
      memoryReader({
        "types.yaml": types,
        "datasource.yaml": defaultDatasourceYaml,
      }),
    ).parse({});
    expect(() => planRepositories(spec, "csharp", {}, parseTypeOptions(types))).toThrow("cache_lookup needs seed rows");
  });

  it("emits in-memory Read from seeds and no CreateCommand", async () => {
    const spec = await DeterministicParser(memoryReader(files())).parse({});
    const models = planRepositories(spec, "csharp", {}, parseTypeOptions(types));
    const csharp = textOf(csharpRepositoryGenerators.generate(models, {}, spec), "GendersRepository.cs");
    expect(csharp).toContain("private static readonly Backend.Types.Datasource.Gender[] Cached");
    expect(csharp).toContain('Name = "Male"');
    expect(csharp).toContain("public override async IAsyncEnumerable");
    expect(csharp).not.toContain("CreateCommand");
    const typescript = textOf(
      typescriptRepositoryGenerators.generate(planRepositories(spec, "typescript", {}, parseTypeOptions(types)), {}, spec),
      "gendersRepository.ts",
    );
    expect(typescript).toContain('name: "Male"');
    expect(typescript).toContain("override async *read");
    expect(typescript).not.toContain("createCommand");
    const rust = textOf(
      rustRepositoryGenerators.generate(planRepositories(spec, "rust", {}, parseTypeOptions(types)), {}, spec),
      "gendersRepository.rs",
    );
    expect(rust).toContain('name: "Male".into()');
    expect(rust).toContain("fn cached()");
    expect(rust).not.toContain("create_command");
  });

  it("plans string ids, extra uuid, skipped seed keys, and a view cache entity", async () => {
    const yaml = `version: 1.0.0
types:
  - token:
      tags: [datasource_type]
      fields:
        - id:
            type: string
            is_id: true
        - uuid:
            type: uuid
        - extra:
            type: string
        - name:
            type: string
      options:
        - readonly_lookup: true
        - cache_lookup: true
  - token_card:
      tags: [view_type]
      inherits: token
      fields: []
      options:
        - readonly_lookup: true
        - cache_lookup: true
  - key:
      tags: [datasource_type]
      fields:
        - id:
            type: uuid
            is_id: true
        - name:
            type: string
      options:
        - readonly_lookup: true
        - cache_lookup: true
`;
    const seedYaml = `version: 1.0.0
seeds:
  - token:
      - id1:
          name: Alpha
          uuid: ignored
          missing: skip
  - token_card:
      - id1:
          name: Alpha
  - key:
      - id1:
          name: Root
`;
    const spec = await DeterministicParser(
      memoryReader({
        "types.yaml": yaml,
        "datasource.yaml": defaultDatasourceYaml,
        "datasource_seeds.yaml": seedYaml,
      }),
    ).parse({});
    const opts = parseTypeOptions(yaml);
    const models = planRepositories(spec, "csharp", {}, opts);
    const token = models.find((item) => item.specName === "token");
    expect(token?.cacheRows?.[0]).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ field: "id", type: "string", value: "1" }),
        expect.objectContaining({ field: "uuid", type: "uuid" }),
        expect.objectContaining({ field: "name", value: "Alpha" }),
      ]),
    );
    expect(token?.cacheRows?.[0]?.some((cell) => cell.field === "missing")).toBe(false);
    const authored = spec.types.find((item) => item.name === "token");
    const table = spec.datasource.find((item) => item.name === "token");
    if (authored === undefined || table === undefined) throw new Error("missing token");
    const ghost = cacheRowsOf(
      authored,
      table,
      { ...authored, ids: ["ghost"], fields: authored.fields.filter((field) => field.name !== "id") },
      spec,
      { readonlyLookup: true, cacheLookup: true },
      true,
    );
    expect(ghost?.[0]).toEqual(expect.arrayContaining([expect.objectContaining({ field: "ghost", type: "integer", value: 1 })]));
    const card = models.find((item) => item.specName === "token_card");
    expect(card?.typeHome).toBe("view");
    const csharp = textOf(csharpRepositoryGenerators.generate(models, {}, spec), "TokenCardsRepository.cs");
    expect(csharp).toContain("Backend.Types.View.TokenCard");
  });

  it("reads options from an included types file", async () => {
    const reader = memoryReader({
      "types.yaml": `version: 1.0.0
includes:
  - file: lookups.yaml
types: []
`,
      "lookups.yaml": `version: 1.0.0
includes:
  - null
  - file: 1
  - other: x
types:
  - gender:
      options:
        - readonly_lookup: true
        - cache_lookup: false
`,
    });
    const opts = await typeOptionsOf(reader);
    expect(opts.get("gender")?.readonlyLookup).toBe(true);
  });

  it("plans cache_lookup for contacts and complex-game lookup types", async () => {
    const here = dirname(fileURLToPath(import.meta.url));
    const filesOf = (dir: string, names: string[]): Record<string, string> =>
      Object.fromEntries(names.filter((name) => existsSync(join(dir, name))).map((name) => [name, readFileSync(join(dir, name), "utf8")]));
    const planSample = async (dir: string, names: Record<string, number>): Promise<void> => {
      const loaded = await loadSpec(nodeFs, dir);
      const spec = await DeterministicParser(memoryReader(loaded.files)).parse(loaded.settings);
      const opts = await typeOptionsOf(
        memoryReader(
          filesOf(dir, [
            "types.yaml",
            "lookups.yaml",
            "base.yaml",
            "contacts-crud-enriched-medium-rest-types.yaml",
            "user-roles-simple-cli-types.yaml",
          ]),
        ),
      );
      const models = planRepositories(spec, "csharp", loaded.settings, opts);
      for (const [name, count] of Object.entries(names)) {
        expect(models.find((model) => model.specName === name)?.cacheRows).toHaveLength(count);
      }
    };
    await planSample(join(here, "../../../samples/contacts-crud-enriched-medium-rest-shared/deterministic"), {
      contact_source: 3,
      address_type: 2,
      phone_type: 1,
    });
    await planSample(join(here, "../../../samples/complex-game-rest-shared/deterministic"), {
      contact_source: 1,
      address_type: 2,
      phone_type: 1,
    });
  });
});
