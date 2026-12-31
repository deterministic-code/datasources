import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { describe, expect, it } from "vitest";
import { withoutIgnored } from "./ignoreSpec.ts";

const names = new Set(["note"]);

describe("withoutIgnored", () => {
  it("returns the same reader when the set is empty", async () => {
    const inner = memoryReader({ "types.yaml": "types: []\n" });
    expect(withoutIgnored(inner, new Set(), "datasource")).toBe(inner);
  });

  it("leaves types.yaml unchanged in datasource mode when the name is absent", async () => {
    const text = "version: 1.0.0\ntypes:\n  - contact:\n      tags: [datasource_type]\n";
    const reader = withoutIgnored(memoryReader({ "types.yaml": text }), names, "datasource");
    expect(await reader.read("types.yaml")).toBe(text);
    expect(await reader.exists("types.yaml")).toBe(true);
  });

  it("does not strip datasource.yaml when hiding types only", async () => {
    const yaml = "version: 1.0.0\ntypes:\n  - note:\n      indexes: []\n";
    const reader = withoutIgnored(memoryReader({ "datasource.yaml": yaml }), names, "types");
    expect(await reader.read("datasource.yaml")).toBe(yaml);
  });

  it("does not strip seeds when hiding types only", async () => {
    const seeds = "version: 1.0.0\nseeds:\n  - note:\n      - id1:\n          title: x\n";
    const reader = withoutIgnored(memoryReader({ "datasource_seeds.yaml": seeds }), names, "types");
    expect(await reader.read("datasource_seeds.yaml")).toBe(seeds);
  });

  it("leaves seed documents that are not a keyed list", async () => {
    const listed = withoutIgnored(memoryReader({ "datasource_seeds.yaml": "[]\n" }), names, "datasource");
    expect(await listed.read("datasource_seeds.yaml")).toBe("[]\n");
    const mapping = withoutIgnored(memoryReader({ "datasource_seeds.yaml": "seeds: {}\n" }), names, "datasource");
    expect(await mapping.read("datasource_seeds.yaml")).toBe("seeds: {}\n");
    const rows = withoutIgnored(
      memoryReader({ "datasource_seeds.yaml": "seeds:\n  - note:\n      - id1: {}\n" }),
      names,
      "datasource",
    );
    expect(await rows.read("datasource_seeds.yaml")).not.toMatch(/note:/);
  });

  it("passes through non-yaml files and services.yaml", async () => {
    const files = {
      "readme.md": "hello",
      "services.yaml": "services: []\n",
      "routes.yaml": "routes: []\n",
      "settings.yaml": "x: 1\n",
      "ignore.yaml": "ignore-types: []\n",
    };
    const reader = withoutIgnored(memoryReader(files), names, "datasource");
    expect(await reader.read("readme.md")).toBe("hello");
    expect(await reader.read("services.yaml")).toBe(files["services.yaml"]);
    expect(await reader.read("routes.yaml")).toBe(files["routes.yaml"]);
    expect(await reader.read("settings.yaml")).toBe(files["settings.yaml"]);
    expect(await reader.read("ignore.yaml")).toBe(files["ignore.yaml"]);
  });

  it("drops keyed types, seeds, and version-diff added/changed/removed", async () => {
    const types = `version: 1.0.0
types:
  - contact:
      tags: [datasource_type]
  - note:
      tags: [datasource_type]
  - leftover: true
`;
    const seeds = `version: 1.0.0
seeds:
  - note:
      - id1:
          title: x
  - contact:
      - id1:
          name: a
`;
    const diff = `types.yaml:
  types:
    added:
      - note:
          tags: [datasource_type]
      - contact:
          tags: [datasource_type]
    changed:
      - note:
          fields: []
    removed:
      - note
      - 1
  extra: true
datasource_seeds.yaml:
  seeds:
    added:
      - note:
          - id1:
              title: x
    changed:
      - note:
          rows: []
    removed:
      - note
services.yaml:
  added: true
datasource.sqlite.yaml:
  types:
    added:
      - note:
          indexes: []
`;
    const reader = withoutIgnored(
      memoryReader({
        "types.yaml": types,
        "datasource.yaml": "types: not-a-list\n",
        "datasource.yaml.authored": "types:\n  - note:\n      indexes: []\n",
        "datasource.sqlite.yaml": "types:\n  - note:\n      indexes: []\n",
        "datasource_seeds.yaml": seeds,
        "datasource_seeds.yaml.authored": seeds,
        "types.yaml.authored": types,
        "version-20261016T000000Z-001/diff.yaml": diff,
        "other.yaml": "[]\n",
      }),
      names,
      "datasource",
    );
    const droppedTypes = await reader.read("types.yaml");
    expect(droppedTypes).not.toMatch(/- note:/);
    expect(droppedTypes).toMatch(/contact:/);
    expect(await reader.read("datasource.yaml")).toBe("types: not-a-list\n");
    expect(await reader.read("datasource.yaml.authored")).not.toMatch(/- note:/);
    expect(await reader.read("datasource.sqlite.yaml")).not.toMatch(/- note:/);
    expect(await reader.read("datasource_seeds.yaml")).not.toMatch(/- note:/);
    expect(await reader.read("datasource_seeds.yaml.authored")).not.toMatch(/- note:/);
    expect(await reader.read("types.yaml.authored")).not.toMatch(/- note:/);
    const rewritten = await reader.read("version-20261016T000000Z-001/diff.yaml");
    expect(rewritten).not.toMatch(/- note:/);
    expect(rewritten).toMatch(/contact:/);
    expect(rewritten).toMatch(/services.yaml:/);
    expect(await reader.read("other.yaml")).toBe("[]\n");
    expect(await reader.read("types.yaml")).toBe(droppedTypes);
  });

  it("leaves a diff whose types delta is not a mapping", async () => {
    const path = "version-20261016T000000Z-001/diff.yaml";
    const reader = withoutIgnored(
      memoryReader({
        [path]: "types.yaml:\n  types: []\nfoo.yaml:\n  added: true\n",
        "version-20261016T000000Z-002/diff.yaml": "[]\n",
        "version-20261016T000000Z-003/diff.yaml": "types.yaml:\n  types:\nfoo.yaml: 1\n",
        "version-20261016T000000Z-004/diff.yaml": "datasource_seeds.yaml:\n  seeds:\n    removed: true\n",
      }),
      names,
      "datasource",
    );
    expect(await reader.read(path)).toMatch(/foo.yaml:/);
    expect(await reader.read("version-20261016T000000Z-002/diff.yaml")).toBe("[]\n");
    expect(await reader.read("version-20261016T000000Z-004/diff.yaml")).toMatch(/removed: true/);
    const odd = withoutIgnored(
      memoryReader({
        "version-20261016T000000Z-005/diff.yaml":
          "types.yaml:\n  types:\n    added: not-a-list\ndatasource.yaml:\n  types: hello\n",
      }),
      names,
      "datasource",
    );
    expect(await odd.read("version-20261016T000000Z-005/diff.yaml")).toMatch(/hello/);
    const scalar = withoutIgnored(
      memoryReader({ "version-20261016T000000Z-006/diff.yaml": "types.yaml: 1\n" }),
      names,
      "datasource",
    );
    expect(await scalar.read("version-20261016T000000Z-006/diff.yaml")).toMatch(/1/);
  });

  it("drops ignored types from a per-module version diff", async () => {
    const path = "versions/identity/version-20261016T000000Z-001/diff.yaml";
    const reader = withoutIgnored(
      memoryReader({
        [path]: `identity.yaml:
  types:
    added:
      - note:
          tags: [datasource_type]
      - user:
          tags: [datasource_type]
identity_datasource_seeds.yaml:
  seeds:
    added:
      - note:
          - id1:
              title: x
`,
      }),
      names,
      "datasource",
    );
    const rewritten = await reader.read(path);
    expect(rewritten).not.toMatch(/- note:/);
    expect(rewritten).toMatch(/user:/);
  });
});
