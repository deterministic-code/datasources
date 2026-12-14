import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { register } from "@deterministic-code/datasources-code-generators/common/sql-dialect";
import { MysqlDriver } from "@deterministic-code/datasources-mysql";
import { SqliteDriver } from "@deterministic-code/datasources-sqlite";
import { describe, expect, it, vi } from "vitest";
import { defaultDatasourceYaml } from "./defaultDatasourceYaml.ts";
import { generateFromFiles } from "./docsGenerate.ts";
import { deterministic } from "./DeterministicProvider.ts";
import { settingsFrom } from "./settingsFlat.ts";

register("sqlite", new SqliteDriver());
register("mysql", new MysqlDriver());

const typesYaml = `version: 1.0.0
types:
  - item:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
`;

describe("generateFromFiles", () => {
  it("returns deterministic.generateTypes entries", async () => {
    const fromHelper = await generateFromFiles({ "types.yaml": typesYaml }, "typescript", "types");
    const fromProvider = await deterministic.generateTypes({
      dialect: "typescript",
      reader: memoryReader({
        "types.yaml": typesYaml,
        "datasource.yaml": defaultDatasourceYaml,
      }),
      settings: settingsFrom(undefined),
    });
    expect(fromHelper.map((entry) => entry.filename)).toEqual(fromProvider.map((entry) => entry.filename));
    expect(fromHelper.length).toBeGreaterThan(0);
    const first = fromProvider[0];
    expect(fromHelper[0]?.contents).toBe(first !== undefined && first.kind === "content" ? first.contents : "");
  });

  it("rejects a missing or blank types.yaml", async () => {
    await expect(generateFromFiles({}, "typescript", "types")).rejects.toThrow("missing types.yaml");
    await expect(generateFromFiles({ "types.yaml": "  \n" }, "typescript", "types")).rejects.toThrow("missing types.yaml");
  });

  it("uses a provided datasource.yaml and ignores a blank one", async () => {
    const provided = await generateFromFiles(
      { "types.yaml": typesYaml, "datasource.yaml": defaultDatasourceYaml, "services.yaml": "  \n" },
      "typescript",
      "types",
    );
    const blank = await generateFromFiles(
      { "types.yaml": typesYaml, "datasource.yaml": "  \n" },
      "typescript",
      "types",
    );
    expect(provided.map((entry) => entry.filename)).toEqual(blank.map((entry) => entry.filename));
    expect(provided.length).toBeGreaterThan(0);
  });

  it("returns repository and service files", async () => {
    const schema = await generateFromFiles({ "types.yaml": typesYaml }, "typescript", "schema");
    expect(schema.some((entry) => entry.filename.endsWith("itemSchema.ts"))).toBe(true);
    expect(schema.some((entry) => entry.contents.includes('type: "string"'))).toBe(true);
    await expect(generateFromFiles({ "types.yaml": typesYaml }, "typescript", "nope" as never)).rejects.toThrow(
      "unknown generate target nope",
    );
    const repositories = await generateFromFiles({ "types.yaml": typesYaml }, "typescript", "repositories");
    expect(repositories.length).toBeGreaterThan(0);
    const services = await generateFromFiles(
      {
        "types.yaml": typesYaml,
        "services.yaml": `version: 1.0.0
services:
  - items:
      tags: [crud_service]
      types: [item]
      methods:
        - get_by_name:
            input: string
            output: item[]
`,
      },
      "typescript",
      "services",
    );
    expect(services.some((entry) => entry.filename.endsWith("itemsService.ts"))).toBe(true);
    expect(services.every((entry) => entry.contents.length > 0)).toBe(true);
    const procedures = await generateFromFiles(
      {
        "types.yaml": typesYaml,
        "services.yaml": `version: 1.0.0
services:
  - items:
      tags: [crud_service]
      types: [item]
      methods:
        - get_by_name:
            input: string
            output: item[]
`,
      },
      "typescript",
      "services",
      "sqlite",
      true,
    );
    const service = procedures.find((entry) => entry.filename.endsWith("itemsService.ts"));
    expect(service?.contents).toContain('ExecuteStoredProcedureStatement("items_get_by_name"');
    expect(service?.contents).not.toContain("new SelectStatement");
  });

  it("returns sql for the selected dialect", async () => {
    const sqlite = await generateFromFiles({ "types.yaml": typesYaml }, "typescript", "sql", "sqlite");
    const mysql = await generateFromFiles({ "types.yaml": typesYaml }, "typescript", "sql", "mysql");
    const sqliteUp = sqlite.find((entry) => entry.filename === "sql/sqlite/migrations/0001_initial_up.sql");
    const mysqlUp = mysql.find((entry) => entry.filename === "sql/mysql/migrations/0001_initial_up.sql");
    expect(sqliteUp?.contents).toContain("CREATE TABLE");
    expect(mysqlUp?.contents).toContain("CREATE TABLE");
    expect(sqlite.some((entry) => entry.filename.includes("/mysql/"))).toBe(false);
    expect(mysql.some((entry) => entry.filename.includes("/sqlite/"))).toBe(false);
    await expect(generateFromFiles({ "types.yaml": typesYaml }, "typescript", "sql", "nope")).rejects.toThrow(
      "unknown sql dialect nope",
    );
  });

  it("adds stored procedure migrations when asked", async () => {
    const audited = `version: 1.0.0
types:
  - user:
      tags: [datasource_type]
      inherits: set
      fields:
        - email:
            type: string
        - created:
            type: datetime
        - updated:
            type: datetime
`;
    const off = await generateFromFiles({ "types.yaml": audited }, "typescript", "sql", "mysql");
    const on = await generateFromFiles({ "types.yaml": audited }, "typescript", "sql", "mysql", true);
    expect(off.some((entry) => entry.filename.includes("stored_procedures"))).toBe(false);
    const up = on.find((entry) => entry.filename === "sql/mysql/migrations/0002_stored_procedures_up.sql");
    expect(up?.contents).toContain("CREATE PROCEDURE");
    const sqlite = await generateFromFiles({ "types.yaml": audited }, "typescript", "sql", "sqlite", true);
    expect(sqlite.some((entry) => entry.filename.includes("stored_procedures"))).toBe(false);
  });

  it("copies a patch entry", async () => {
    const spy = vi.spyOn(deterministic, "generateTypes").mockResolvedValueOnce([
      { kind: "patch", filename: "a.txt", content: "patched" },
    ]);
    try {
      await expect(generateFromFiles({ "types.yaml": typesYaml }, "typescript", "types")).resolves.toEqual([
        { filename: "a.txt", contents: "patched" },
      ]);
    } finally {
      spy.mockRestore();
    }
  });
});
