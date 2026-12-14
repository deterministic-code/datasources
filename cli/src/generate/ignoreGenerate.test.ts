import { parse, stringify } from "yaml";
import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { DeterministicParser } from "@deterministic-code/deterministic-generators-common/parser";
import { describe, expect, it } from "vitest";
import { defaultDatasourceYaml } from "./defaultDatasourceYaml.ts";
import { deterministic } from "./DeterministicProvider.ts";
import type { Dialect } from "./GenerateRequest.ts";
import { parseIgnoreList } from "./ignoreList.ts";
import { planRepositories } from "./RepositoryPlan.ts";

const idName = (extra = ""): string => `        - id:
            type: integer
            is_id: true
        - name:
            type: string
${extra}`;

const pair = `version: 1.0.0
types:
  - contact:
      tags: [datasource_type]
      fields:
${idName()}
  - note:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - title:
            type: string
`;

const servicesYaml = `version: 1.0.0
services:
  - contacts:
      tags: [crud_service]
      types: [contact]
      methods:
        - get_by_name:
            input: string
            output: contact[]
  - notes:
      tags: [crud_service]
      types: [note]
      methods:
        - get_by_title:
            input: string
            output: note[]
`;

const datasourceYaml = `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types:
  - note:
      indexes:
        - note_title:
            fields: [title]
            is_unique: true
`;

const seedsYaml = `version: 1.0.0
seeds:
  - note:
      - id1:
          title: leftover
  - contact:
      - id1:
          name: ada
`;

const filesOf = (ignore?: string): Record<string, string> => ({
  "types.yaml": pair,
  "datasource.yaml": datasourceYaml,
  "datasource_seeds.yaml": seedsYaml,
  "services.yaml": servicesYaml,
  ...(ignore === undefined ? {} : { "ignore.yaml": ignore }),
});

const request = (
  dialect: Dialect,
  files: Record<string, string>,
  log?: (line: string) => void,
) => ({
  dialect,
  reader: memoryReader(files),
  settings: { "backend.datasources": "sqlite" },
  env: { INSTALLED_PROVIDERS: "sqlite" },
  log,
});

const names = (entries: { filename: string }[]): string[] => entries.map((entry) => entry.filename);

const sqlOf = async (files: Record<string, string>): Promise<string> =>
  (await deterministic.generateDatasource(request("typescript", files)))
    .map((entry) => entry.contents ?? "")
    .join("\n");

const has = (entries: { filename: string }[], pattern: RegExp): boolean =>
  names(entries).some((name) => pattern.test(name));

describe("ignore.yaml generate", () => {
  it("matches today when ignore.yaml is missing", async () => {
    const files = filesOf();
    const withEmpty = filesOf("ignore-types: []\n");
    const types = await deterministic.generateTypes(request("typescript", files));
    const empty = await deterministic.generateTypes(request("typescript", withEmpty));
    expect(names(types).sort()).toEqual(names(empty).sort());
    const repos = await deterministic.generateRepositories(request("typescript", files));
    const emptyRepos = await deterministic.generateRepositories(request("typescript", withEmpty));
    expect(names(repos).sort()).toEqual(names(emptyRepos).sort());
  });

  it("omits only the repository and its services when repositories is set", async () => {
    const files = filesOf("ignore-types:\n  - note: repositories\n");
    const types = await deterministic.generateTypes(request("typescript", files));
    const repos = await deterministic.generateRepositories(request("typescript", files));
    const services = await deterministic.generateServices(request("typescript", files));
    const sql = await sqlOf(files);
    expect(has(types, /note\.(ts|cs|rs)$/i)).toBe(true);
    expect(has(repos, /notesRepository\.(ts|cs|rs)$/i)).toBe(false);
    expect(has(repos, /contactsRepository\.(ts|cs|rs)$/i)).toBe(true);
    expect(has(services, /notesService/i)).toBe(false);
    expect(has(services, /contactsService/i)).toBe(true);
    expect(sql).toMatch(/CREATE TABLE "notes"/);
    expect(sql).toMatch(/CREATE TABLE "contacts"/);
  });

  it("omits only the crud_service when services is set", async () => {
    const files = filesOf("ignore-types:\n  - note: services\n");
    const types = await deterministic.generateTypes(request("typescript", files));
    const repos = await deterministic.generateRepositories(request("typescript", files));
    const logs: string[] = [];
    const services = await deterministic.generateServices(request("typescript", files, (line) => logs.push(line)));
    const sql = await sqlOf(files);
    expect(has(types, /note\.ts$/i)).toBe(true);
    expect(has(repos, /notesRepository\.ts$/i)).toBe(true);
    expect(has(services, /notesService/i)).toBe(false);
    expect(has(services, /contactsService/i)).toBe(true);
    expect(logs).toEqual(["skipping service 'notes' bound to ignored type 'note'"]);
    expect(sql).toMatch(/CREATE TABLE "notes"/);
  });

  it("omits the table, indexes, and seeds when datasource is set", async () => {
    const files = filesOf("ignore-types:\n  - note: datasource\n");
    const types = await deterministic.generateTypes(request("typescript", files));
    const repos = await deterministic.generateRepositories(request("typescript", files));
    const services = await deterministic.generateServices(request("typescript", files));
    const sql = await sqlOf(files);
    expect(has(types, /note\.ts$/i)).toBe(true);
    expect(has(repos, /notesRepository\.ts$/i)).toBe(true);
    expect(has(services, /notesService/i)).toBe(true);
    expect(sql).not.toMatch(/CREATE TABLE "notes"/);
    expect(sql).not.toMatch(/note_title/);
    expect(sql).not.toMatch(/INSERT INTO "notes"/);
    expect(sql).not.toMatch(/DROP TABLE "notes"/);
    expect(sql).toMatch(/CREATE TABLE "contacts"/);
    expect(sql).toMatch(/INSERT INTO "contacts"/);
    expect(sql).toMatch(/DROP TABLE IF EXISTS "contacts"/);
  });

  it("omits every output for all in each language", async () => {
    const files = filesOf("ignore-types:\n  - note: all\n");
    for (const dialect of ["csharp", "typescript", "rust"] as const) {
      const types = await deterministic.generateTypes(request(dialect, files));
      const schema = await deterministic.generateSchema(request(dialect, files));
      const repos = await deterministic.generateRepositories(request(dialect, files));
      const services = await deterministic.generateServices(request(dialect, files));
      const sql = (await deterministic.generateDatasource(request(dialect, files)))
        .map((entry) => entry.contents ?? "")
        .join("\n");
      expect(has(types, /note\.(ts|cs|rs)$/i)).toBe(false);
      expect(has(schema, /noteSchema\.(ts|cs)$|note_schema\.rs$/i)).toBe(false);
      expect(has(repos, /notesRepository\.(ts|cs|rs)$/i)).toBe(false);
      expect(has(services, /notesService/i)).toBe(false);
      expect(has(types, /contact\.(ts|cs|rs)$/i)).toBe(true);
      expect(has(repos, /contactsRepository\.(ts|cs|rs)$/i)).toBe(true);
      expect(sql).not.toMatch(/CREATE TABLE "notes"/);
      expect(sql).not.toMatch(/DROP TABLE "notes"/);
      expect(sql).toMatch(/CREATE TABLE "contacts"/);
    }
  });

  it("drops a dictionary repository when the table's repositories are ignored", async () => {
    const files = {
      "types.yaml": `version: 1.0.0
types:
  - setting:
      tags: [datasource_type]
      fields:
        - name:
            type: string
            is_id: true
        - value:
            type: string
  - settings_map:
      tags: [view_type]
      inherits: dictionary
      fields:
        - key:
            type: string
            references: setting.name
        - value:
            type: string
            references: setting.value
`,
      "datasource.yaml": defaultDatasourceYaml,
      "ignore.yaml": "ignore-types:\n  - setting: repositories\n",
    };
    const spec = await DeterministicParser(memoryReader(files)).parse({ "backend.datasources": "sqlite" });
    const ignore = parseIgnoreList(files["ignore.yaml"]!, spec);
    const models = planRepositories(spec, "csharp", { "backend.datasources": "sqlite" }, undefined, ignore.repositories);
    expect(models.map((model) => model.specName)).not.toContain("setting");
    expect(models.map((model) => model.specName)).not.toContain("settings_map");
    const types = await deterministic.generateTypes(request("csharp", files));
    expect(has(types, /SettingsMap\.cs$/)).toBe(true);
  });

  it("succeeds when a parent and child are both ignored", async () => {
    const files = {
      "types.yaml": `version: 1.0.0
types:
  - contact:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - addresses:
            type: address[]
            references: address.contact_id
  - address:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - contact_id:
            references: contact.id
`,
      "datasource.yaml": defaultDatasourceYaml,
      "ignore.yaml": "ignore-types:\n  - contact: repositories\n  - address: repositories\n",
    };
    const spec = await DeterministicParser(memoryReader(files)).parse({ "backend.datasources": "sqlite" });
    const ignore = parseIgnoreList(files["ignore.yaml"]!, spec);
    expect(() =>
      planRepositories(spec, "csharp", { "backend.datasources": "sqlite" }, undefined, ignore.repositories),
    ).not.toThrow();
    await expect(deterministic.generateRepositories(request("csharp", files))).resolves.toBeDefined();
  });

  it("rejects a kept repository that points at a skipped one", async () => {
    const files = {
      "types.yaml": `version: 1.0.0
types:
  - contact:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - addresses:
            type: address[]
            references: address.contact_id
  - address:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - contact_id:
            references: contact.id
`,
      "datasource.yaml": defaultDatasourceYaml,
      "ignore.yaml": "ignore-types:\n  - address: repositories\n",
    };
    await expect(deterministic.generateRepositories(request("csharp", files))).rejects.toThrow(
      /contact repository depends on ignored address/,
    );
  });

  it("rejects a kept type whose field type is ignored", async () => {
    const files = {
      "types.yaml": `version: 1.0.0
types:
  - user:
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
        - author:
            type: user
            references: user.id
`,
      "datasource.yaml": defaultDatasourceYaml,
      "ignore.yaml": "ignore-types:\n  - user: [types, repositories]\n",
    };
    await expect(deterministic.generateTypes(request("typescript", files))).rejects.toThrow(
      /note\.author depends on ignored type user/,
    );
  });

  it("rejects a kept table with a foreign key to an ignored table", async () => {
    const files = {
      "types.yaml": `version: 1.0.0
types:
  - gender:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
  - contact:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - gender_id:
            references: gender.id
`,
      "datasource.yaml": defaultDatasourceYaml,
      "ignore.yaml": "ignore-types:\n  - gender: datasource\n",
    };
    await expect(deterministic.generateDatasource(request("typescript", files))).rejects.toThrow(
      /contact foreign key to ignored table gender/,
    );
  });

  it("omits an ignored table from version-replay migrations without DROP", async () => {
    const types = pair;
    const path = "version-20261016T000000Z-001/diff.yaml";
    const files = {
      ...filesOf("ignore-types:\n  - note: datasource\n"),
      "types.yaml.authored": types,
      "datasource.yaml.authored": datasourceYaml,
      [path]: stringify({
        "types.yaml": { added: true, content: parse(types) },
        "datasource.yaml": { added: true, content: parse(datasourceYaml) },
        "datasource_seeds.yaml": { added: true, content: parse(seedsYaml) },
      }),
    };
    const sql = (
      await deterministic.generateDatasource({
        ...request("typescript", files),
        settings: { "backend.datasources": "sqlite", "version.diffs": path },
      })
    )
      .map((entry) => entry.contents ?? "")
      .join("\n");
    expect(sql).toMatch(/CREATE TABLE "contacts"/);
    expect(sql).not.toMatch(/CREATE TABLE "notes"/);
    expect(sql).not.toMatch(/DROP TABLE "notes"/);
    expect(sql).not.toMatch(/note_title/);
    expect(sql).not.toMatch(/INSERT INTO "notes"/);
  });
});
