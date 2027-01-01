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
import { convertCacheExpr, specDefaultText, cacheRowsOf } from "./cacheLookup.ts";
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
  - phone_type:
      tags: [datasource_type, readonly_lookup]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
`;

const lookupOptions = `  - gender:
      options:
        - readonly_lookup: true
        - cache_lookup: true
`;

const datasourceYaml = (listed: string): string => defaultDatasourceYaml.replace("types: []", `types:\n${listed}`);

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
  "datasource.yaml": datasourceYaml(lookupOptions),
  "datasource_seeds.yaml": seeds,
});

const textOf = (entries: { kind: string; filename: string; contents?: string }[], filename: string): string => {
  const entry = entries.find((item) => item.filename.endsWith(filename));
  if (entry === undefined || entry.kind !== "content" || entry.contents === undefined) throw new Error(`missing ${filename}`);
  return entry.contents;
};

describe("type options", () => {
  it("parses readonly_lookup and cache_lookup", () => {
    const opts = parseTypeOptions(datasourceYaml(lookupOptions));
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

  it("formats seed values as spec default tokens", () => {
    expect(specDefaultText("string", null)).toBeUndefined();
    expect(specDefaultText("datetime", "2020-01-01T00:00:00Z")).toBe("DateTime('2020-01-01T00:00:00Z')");
    expect(specDefaultText("uuid", "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")).toBe(
      "uuid('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa')",
    );
    expect(specDefaultText("binary", [1, 2])).toBe("Hex('0102')");
    expect(specDefaultText("boolean", true)).toBe("true");
    expect(specDefaultText("integer", 3)).toBe("3");
    expect(specDefaultText("datetime", "UtcNow")).toBe("UtcNow");
    expect(specDefaultText("mystery", "x")).toBe("String");
    expect(convertCacheExpr({ convert: () => null }, "string", "x", "null")).toBe("null");
  });

  it("treats the readonly_lookup option as the existing tag", async () => {
    const spec = await DeterministicParser(memoryReader(files())).parse({});
    const options = parseTypeOptions(datasourceYaml(lookupOptions));
    const models = planRepositories(spec, "csharp", {}, options);
    expect(models.find((model) => model.specName === "gender")?.readonly).toBe(true);
    expect(models.find((model) => model.specName === "phone_type")?.readonly).toBe(true);
  });

  it("plans cache rows from seeds", async () => {
    const spec = await DeterministicParser(memoryReader(files())).parse({});
    const model = planRepositories(spec, "csharp", {}, parseTypeOptions(datasourceYaml(lookupOptions))).find(
      (item) => item.specName === "gender",
    );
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
`;
    const datasource = datasourceYaml(`  - gender:
      options:
        - cache_lookup: true
`);
    const spec = await DeterministicParser(
      memoryReader({
        "types.yaml": yaml,
        "datasource.yaml": datasource,
        "datasource_seeds.yaml": seeds,
      }),
    ).parse({});
    expect(() => planRepositories(spec, "csharp", {}, parseTypeOptions(datasource))).toThrow(
      "cache_lookup requires readonly_lookup",
    );
  });

  it("fails cache_lookup without seeds", async () => {
    const spec = await DeterministicParser(
      memoryReader({
        "types.yaml": types,
        "datasource.yaml": datasourceYaml(lookupOptions),
      }),
    ).parse({});
    expect(() => planRepositories(spec, "csharp", {}, parseTypeOptions(datasourceYaml(lookupOptions)))).toThrow(
      "cache_lookup needs seed rows",
    );
  });

  it("emits in-memory Read from seeds and no CreateCommand", async () => {
    const spec = await DeterministicParser(memoryReader(files())).parse({});
    const models = planRepositories(spec, "csharp", {}, parseTypeOptions(datasourceYaml(lookupOptions)));
    const csharp = textOf(csharpRepositoryGenerators.generate(models, {}, spec), "GendersRepository.cs");
    expect(csharp).toContain("private static readonly Backend.Types.Datasource.Gender[] Cached");
    expect(csharp).toContain('Name = "Male"');
    expect(csharp).toContain("public override async IAsyncEnumerable");
    expect(csharp).not.toContain("CreateCommand");
    const typescript = textOf(
      typescriptRepositoryGenerators.generate(
        planRepositories(spec, "typescript", {}, parseTypeOptions(datasourceYaml(lookupOptions))),
        {},
        spec,
      ),
      "gendersRepository.ts",
    );
    expect(typescript).toContain('name: "Male"');
    expect(typescript).toContain("override async *read");
    expect(typescript).not.toContain("createCommand");
    const rustFiles = rustRepositoryGenerators.generate(
      planRepositories(spec, "rust", {}, parseTypeOptions(datasourceYaml(lookupOptions))),
      {},
      spec,
    );
    const rust = textOf(rustFiles, "gendersRepository.rs");
    expect(rust).toContain('name: String::from("Male")');
    expect(rust).toContain("pub fn read<'a>");
    expect(rust).toContain("impl IReadonlyRepository<Gender> for GendersRepository");
    expect(rust).toContain("async fn read_rows_where");
    expect(rust).toContain("pub fn create_readonly(connection: Arc<dyn Connection>) -> Result<Self>");
    expect(rust).toContain("Self::new(connection)");
    expect(rust).not.toContain("fn cached()");
    expect(rust).not.toContain("forward_repository!(cache");
    expect(rust).toContain("pub fn genders_row_repository(connection: Arc<dyn Connection>) -> Result<GendersRepository>");
    expect(rust).toContain("GendersRepository::new(connection)");
    expect(rust).not.toContain("fn cache_items");
    expect(rust).not.toContain("struct CacheRead");
    expect(rust).not.toContain("create_command");
    expect(textOf(rustFiles, "phoneTypesRepository.rs")).toContain(
      "pub fn phone_types_row_repository(connection: Arc<dyn Connection>) -> Result<ReadonlyRepository<datasources::Row>>",
    );
  });

  it("emits cache cells through each language default value converter", async () => {
    const yaml = `version: 1.0.0
types:
  - stamp:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - when:
            type: datetime
        - token:
            type: uuid
        - flag:
            type: boolean
        - blob:
            type: binary
        - note:
            type: string
            is_nullable: true
        - hint:
            type: string
            is_nullable: true
`;
    const datasource = datasourceYaml(`  - stamp:
      options:
        - readonly_lookup: true
        - cache_lookup: true
`);
    const seedYaml = `version: 1.0.0
seeds:
  - stamp:
      - id1:
          when: 2020-01-01T00:00:00Z
          token: aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa
          flag: true
          blob: "0102"
          note:
          hint: hi
`;
    const spec = await DeterministicParser(
      memoryReader({
        "types.yaml": yaml,
        "datasource.yaml": datasource,
        "datasource_seeds.yaml": seedYaml,
      }),
    ).parse({});
    const opts = parseTypeOptions(datasource);
    const settings = { "backend.datasources": "sqlite" };
    const csharp = textOf(
      csharpRepositoryGenerators.generate(planRepositories(spec, "csharp", settings, opts), settings, spec),
      "StampsRepository.cs",
    );
    expect(csharp).toContain("DateTime.Parse");
    expect(csharp).toContain("Guid.Parse");
    expect(csharp).toContain("new byte[] { 1, 2 }");
    expect(csharp).toContain("null");
    const typescript = textOf(
      typescriptRepositoryGenerators.generate(planRepositories(spec, "typescript", settings, opts), settings, spec),
      "stampsRepository.ts",
    );
    expect(typescript).toContain('new Date("2020-01-01T00:00:00Z")');
    expect(typescript).toContain("Buffer.from([1, 2])");
    const rust = textOf(
      rustRepositoryGenerators.generate(planRepositories(spec, "rust", settings, opts), settings, spec),
      "stampsRepository.rs",
    );
    expect(rust).toContain("Uuid::parse_str");
    expect(rust).toContain("datasources::chrono::");
    expect(rust).toContain('Some(String::from("hi"))');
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
  - token_card:
      tags: [view_type]
      inherits: token
      fields: []
  - key:
      tags: [datasource_type]
      fields:
        - id:
            type: uuid
            is_id: true
        - name:
            type: string
`;
    const datasource = datasourceYaml(`  - token:
      options:
        - readonly_lookup: true
        - cache_lookup: true
  - token_card:
      options:
        - readonly_lookup: true
        - cache_lookup: true
  - key:
      options:
        - readonly_lookup: true
        - cache_lookup: true
`);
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
        "datasource.yaml": datasource,
        "datasource_seeds.yaml": seedYaml,
      }),
    ).parse({});
    const opts = parseTypeOptions(datasource);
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

  it("reads options from an included datasource file", async () => {
    const reader = memoryReader({
      "datasource.yaml": `version: 1.0.0
includes:
  - not-a-map
  - []
  - file: lookups.yaml
types: []
`,
      "datasource.sqlite.yaml": "version: 1.0.0\n",
      "lookups.yaml": `version: 1.0.0
includes:
  - null
  - true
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

  it("reads options from a module-folder datasource include", async () => {
    const reader = memoryReader({
      "datasource.yaml": `version: 1.0.0
includes:
  - file: identity/datasource.yaml
types: []
`,
      "identity/datasource.yaml": `version: 1.0.0
types:
  - gender:
      options:
        - readonly_lookup: true
`,
    });
    const opts = await typeOptionsOf(reader);
    expect(opts.get("gender")?.readonlyLookup).toBe(true);
  });

  it("plans cache_lookup for contacts and complex-game lookup types", async () => {
    const here = dirname(fileURLToPath(import.meta.url));
    const planSample = async (dir: string, names: Record<string, number>): Promise<void> => {
      const loaded = await loadSpec(nodeFs, dir);
      const spec = await DeterministicParser(memoryReader(loaded.files)).parse(loaded.settings);
      const opts = await typeOptionsOf(memoryReader(loaded.files));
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
