import { parse, stringify } from "yaml";
import { afterEach, describe, expect, it } from "vitest";
import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { createCasing } from "./default-casing.ts";
import { forgetDialects, requireDialect } from "./sql-dialect.ts";
import { versionMigrationFiles } from "./version-migrations.ts";

afterEach(() => {
  forgetDialects();
});

const baseYaml = `version: 1.0.0
types:
  - base:
      fields:
        - id:
            type: integer
            is_id: true
`;

const otherYaml = (include: string): string => `version: 1.0.0
includes:
  - file: ${include}
types:
  - topic:
      tags: [datasource_type]
      inherits: base
      fields: []
`;

const cmsYaml = (include: string, caption: boolean): string => `version: 1.0.0
includes:
  - file: ${include}
types:
  - language:
      tags: [datasource_type]
      inherits: base
      fields:
        - topic_id:
            references: topic.id
        - name:
            type: string
${
  caption
    ? `        - caption:
            type: string
            is_nullable: true
`
    : ""
}`;

const addedYaml = (path: string, text: string): string =>
  stringify({
    [path]: {
      added: true,
      content: parse(text),
    },
  });

const captionDiff = (path: string): string =>
  stringify({
    [path]: {
      types: {
        changed: [
          {
            language: {
              fields: {
                added: [{ caption: { type: "string", is_nullable: true } }],
              },
            },
          },
        ],
      },
    },
  });

const bodies = (files: { path: string; content: string }[]): Record<string, string> =>
  Object.fromEntries(files.map((file) => [file.path.replace(/^\d+_/, ""), file.content]));

const run = async (files: Record<string, string>, settings: Record<string, string>) => {
  requireDialect("sqlite");
  return versionMigrationFiles(
    "sqlite",
    { reader: memoryReader(files), settings },
    createCasing(settings),
    { typesYaml: files["types.yaml"], datasourceYaml: files["datasource.yaml"] },
  );
};

const datasourceYaml = `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types: []
`;

const diffs = [
  "versions/other/version-20261016T083400Z-001/diff.yaml",
  "versions/cms/version-20261016T083400Z-001/diff.yaml",
  "versions/cms/version-20261016T083400Z-002/diff.yaml",
];

describe("versionMigrationFiles", () => {
  it("emits folder-layout migrations that inherit through ../ includes", async () => {
    const other = otherYaml("../base.yaml");
    const cms = cmsYaml("../base.yaml\n  - file: ../other/types.yaml", false);
    const cmsNext = cmsYaml("../base.yaml\n  - file: ../other/types.yaml", true);
    const result = await run(
      {
        "base.yaml": baseYaml,
        "other/types.yaml": other,
        "cms/types.yaml": cmsNext,
        "types.yaml": `version: 1.0.0
includes:
  - file: other/types.yaml
  - file: cms/types.yaml
types: []
`,
        "datasource.yaml": datasourceYaml,
        [diffs[0]!]: addedYaml("other/types.yaml", other),
        [diffs[1]!]: addedYaml("cms/types.yaml", cms),
        [diffs[2]!]: captionDiff("cms/types.yaml"),
      },
      {
        "version.layout": "modules",
        "version.modules": "other,cms",
        "version.files.other": "other/types.yaml",
        "version.files.cms": "cms/types.yaml",
        "version.depends.cms": "other",
        "version.diffs": diffs.join("\n"),
      },
    );
    const initial = result.files.find((file) => file.path.endsWith("cms_initial_up.sql"));
    expect(initial?.content).toMatch(/CREATE TABLE/i);
    expect(initial?.content).toMatch(/"languages"/);
    const second = result.files.find((file) => /cms_0002_up\.sql$/.test(file.path));
    expect(second?.content).toMatch(/ADD COLUMN/i);
    expect(second?.content).toMatch(/caption/i);
  });

  it("emits the same SQL bodies for flat and folder layouts", async () => {
    const otherFolder = otherYaml("../base.yaml");
    const cmsFolder = cmsYaml("../base.yaml\n  - file: ../other/types.yaml", false);
    const cmsFolderNext = cmsYaml("../base.yaml\n  - file: ../other/types.yaml", true);
    const otherFlat = otherYaml("base.yaml");
    const cmsFlat = cmsYaml("base.yaml\n  - file: other.yaml", false);
    const cmsFlatNext = cmsYaml("base.yaml\n  - file: other.yaml", true);
    const folder = await run(
      {
        "base.yaml": baseYaml,
        "other/types.yaml": otherFolder,
        "cms/types.yaml": cmsFolderNext,
        "types.yaml": `version: 1.0.0
includes:
  - file: other/types.yaml
  - file: cms/types.yaml
types: []
`,
        "datasource.yaml": datasourceYaml,
        [diffs[0]!]: addedYaml("other/types.yaml", otherFolder),
        [diffs[1]!]: addedYaml("cms/types.yaml", cmsFolder),
        [diffs[2]!]: captionDiff("cms/types.yaml"),
      },
      {
        "version.layout": "modules",
        "version.modules": "other,cms",
        "version.files.other": "other/types.yaml",
        "version.files.cms": "cms/types.yaml",
        "version.depends.cms": "other",
        "version.diffs": diffs.join("\n"),
      },
    );
    const flat = await run(
      {
        "base.yaml": baseYaml,
        "other.yaml": otherFlat,
        "cms.yaml": cmsFlatNext,
        "types.yaml": `version: 1.0.0
includes:
  - file: other.yaml
  - file: cms.yaml
types: []
`,
        "datasource.yaml": datasourceYaml,
        [diffs[0]!]: addedYaml("other.yaml", otherFlat),
        [diffs[1]!]: addedYaml("cms.yaml", cmsFlat),
        [diffs[2]!]: captionDiff("cms.yaml"),
      },
      {
        "version.layout": "modules",
        "version.modules": "other,cms",
        "version.files.other": "other.yaml",
        "version.files.cms": "cms.yaml",
        "version.depends.cms": "other",
        "version.diffs": diffs.join("\n"),
      },
    );
    expect(bodies(folder.files)).toEqual(bodies(flat.files));
  });

  it("replays an old flat include after the target file moved_from into a folder", async () => {
    const endpoints = `version: 1.0.0
types:
  - endpoint:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
`;
    const quotas = (caption: boolean): string => `version: 1.0.0
includes:
  - file: endpoints.yaml
types:
  - quota:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - endpoint_id:
            references: endpoint.id
        - name:
            type: string
${
  caption
    ? `        - caption:
            type: string
            is_nullable: true
`
    : ""
}`;
    const quotasDiffs = [
      "versions/endpoints/version-20261016T083400Z-001/diff.yaml",
      "versions/quotas/version-20261016T083400Z-001/diff.yaml",
      "versions/endpoints/version-20261016T083400Z-002/diff.yaml",
      "versions/quotas/version-20261016T083400Z-003/diff.yaml",
    ];
    const result = await run(
      {
        "endpoints/types.yaml": endpoints,
        "quotas.yaml": quotas(true),
        "types.yaml": `version: 1.0.0
includes:
  - file: endpoints/types.yaml
  - file: quotas.yaml
types: []
`,
        "datasource.yaml": datasourceYaml,
        [quotasDiffs[0]!]: addedYaml("endpoints.yaml", endpoints),
        [quotasDiffs[1]!]: addedYaml("quotas.yaml", quotas(false)),
        [quotasDiffs[2]!]: stringify({ "endpoints/types.yaml": { moved_from: "endpoints.yaml" } }),
        [quotasDiffs[3]!]: addedYaml("quotas.yaml", quotas(true)),
      },
      {
        "version.layout": "modules",
        "version.modules": "endpoints,quotas",
        "version.files.endpoints": "endpoints/types.yaml",
        "version.files.quotas": "quotas.yaml",
        "version.depends.quotas": "endpoints",
        "version.diffs": quotasDiffs.join("\n"),
      },
    );
    const third = result.files.find((file) => /quotas_0003_up\.sql$/.test(file.path));
    expect(third?.content).toMatch(/ADD COLUMN/i);
    expect(third?.content).toMatch(/caption/i);
  });

  it("resolves a removed flat include to the folder types.yaml when moved_from is missing", async () => {
    const endpoints = `version: 1.0.0
types:
  - endpoint:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
`;
    const quotas = (caption: boolean): string => `version: 1.0.0
includes:
  - file: endpoints.yaml
types:
  - quota:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - endpoint_id:
            references: endpoint.id
        - name:
            type: string
${
  caption
    ? `        - caption:
            type: string
            is_nullable: true
`
    : ""
}`;
    const paths = [
      "versions/endpoints/version-20261016T083400Z-001/diff.yaml",
      "versions/quotas/version-20261016T083400Z-001/diff.yaml",
      "versions/endpoints/version-20261016T083400Z-002/diff.yaml",
      "versions/quotas/version-20261016T083400Z-003/diff.yaml",
    ];
    const result = await run(
      {
        "endpoints/types.yaml": endpoints,
        "quotas.yaml": quotas(true),
        "types.yaml": `version: 1.0.0
includes:
  - file: endpoints/types.yaml
  - file: quotas.yaml
types: []
`,
        "datasource.yaml": datasourceYaml,
        [paths[0]!]: addedYaml("endpoints.yaml", endpoints),
        [paths[1]!]: addedYaml("quotas.yaml", quotas(false)),
        [paths[2]!]: stringify({
          "endpoints.yaml": { removed: true },
          "endpoints/types.yaml": { added: true, content: parse(endpoints) },
        }),
        [paths[3]!]: addedYaml("quotas.yaml", quotas(true)),
      },
      {
        "version.layout": "modules",
        "version.modules": "endpoints,quotas",
        "version.files.endpoints": "endpoints/types.yaml",
        "version.files.quotas": "quotas.yaml",
        "version.depends.quotas": "endpoints",
        "version.diffs": paths.join("\n"),
      },
    );
    const third = result.files.find((file) => /quotas_0003_up\.sql$/.test(file.path));
    expect(third?.content).toMatch(/ADD COLUMN/i);
    expect(third?.content).toMatch(/caption/i);
  });
});
