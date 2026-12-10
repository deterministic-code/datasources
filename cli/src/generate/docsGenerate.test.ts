import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { describe, expect, it, vi } from "vitest";
import { defaultDatasourceYaml } from "./defaultDatasourceYaml.ts";
import { generateFromFiles } from "./docsGenerate.ts";
import { deterministic } from "./DeterministicProvider.ts";
import { settingsFrom } from "./settingsFlat.ts";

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
