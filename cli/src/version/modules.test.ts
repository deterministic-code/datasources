import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { Fs } from "../io.ts";
import { discoverModules, moduleOrder, resolveInclude, stemOf, usesModuleVersions } from "./modules.ts";

const tree = (files: Record<string, string>): Fs => ({
  readFile: async (path) => {
    const text = files[path];
    if (text === undefined) throw new Error("ENOENT");
    return text;
  },
  writeFile: async () => {},
  readdir: async (path) => {
    const prefix = path.endsWith("/") ? path : `${path}/`;
    const names = new Set<string>();
    for (const file of Object.keys(files)) {
      if (!file.startsWith(prefix)) continue;
      const name = file.slice(prefix.length).split("/")[0];
      if (name) names.add(name);
    }
    return [...names];
  },
  unlink: async () => {},
});

describe("modules", () => {
  it("uses the parent directory when the included file is types.yaml", () => {
    expect(stemOf("users/types.yaml")).toBe("users");
    expect(stemOf("accounts_ledger.yaml")).toBe("accounts_ledger");
    expect(stemOf("types.yaml")).toBe("types");
  });

  it("resolves includes relative to the including file", () => {
    expect(resolveInclude("types.yaml", "accounts_ledger/types.yaml")).toBe("accounts_ledger/types.yaml");
    expect(resolveInclude("accounts_ledger/types.yaml", "../base.yaml")).toBe("base.yaml");
    expect(resolveInclude("accounts_ledger/types.yaml", "extra.yaml")).toBe("accounts_ledger/extra.yaml");
    expect(resolveInclude("types.yaml", "/abs.yaml")).toBe("abs.yaml");
    expect(resolveInclude("identity/types.yaml", "./extra.yaml")).toBe("identity/extra.yaml");
    expect(resolveInclude("identity\\types.yaml", "extra.yaml")).toBe("identity/extra.yaml");
  });

  it("discovers included stems, root files, and a cross-module foreign key", async () => {
    const dir = "app";
    const modules = await discoverModules(
      tree({
        [join(dir, "types.yaml")]: `version: 1.0.0
includes:
  - file: identity.yaml
  - file: applications.yaml
types: []
`,
        [join(dir, "identity.yaml")]: `version: 1.0.0
types:
  - user:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
`,
        [join(dir, "applications.yaml")]: `version: 1.0.0
types:
  - application:
      tags: [datasource_type]
      inherits: user
      fields:
        - owner_id:
            references: user.id
`,
        [join(dir, "applications_datasource_seeds.yaml")]: "seeds: []\n",
        [join(dir, "datasource.yaml")]: "types: []\n",
        [join(dir, "ignore.yaml")]: "ignore-types: []\n",
      }),
      dir,
    );
    expect(modules.map((module) => module.name).sort()).toEqual(["applications", "identity", "root"]);
    expect(modules.find((module) => module.name === "identity")?.files).toEqual(["identity.yaml"]);
    expect(modules.find((module) => module.name === "applications")?.files).toEqual([
      "applications.yaml",
      "applications_datasource_seeds.yaml",
    ]);
    expect(modules.find((module) => module.name === "applications")?.dependsOn).toEqual(["identity"]);
    expect(moduleOrder(modules)).toEqual(["identity", "applications", "root"]);
  });

  it("follows nested includes when deriving dependsOn and skips an include cycle", async () => {
    const dir = "app";
    const modules = await discoverModules(
      tree({
        [join(dir, "types.yaml")]: `includes:
  - file: identity.yaml
  - file: notes.yaml
types: []
`,
        [join(dir, "identity.yaml")]: `types:
  - user:
      fields:
        - id:
            type: integer
            is_id: true
`,
        [join(dir, "notes.yaml")]: `includes:
  - file: extras.yaml
  - file: notes.yaml
types:
  - note:
      fields:
        - user_id:
            references: user.id
`,
        [join(dir, "extras.yaml")]: `includes:
  - file: notes.yaml
types:
  - extra:
      fields: []
`,
      }),
      dir,
    );
    expect(modules.find((module) => module.name === "notes")?.dependsOn).toEqual(["identity"]);
  });

  it("reads array references, skips shapeless fields, and keeps override file lists", async () => {
    const dir = "app";
    const modules = await discoverModules(
      tree({
        [join(dir, "types.yaml")]: "types: []\n",
        [join(dir, "odd.yaml")]: `types:
  - odd:
      fields:
        - skip: true
        - other_id:
            references: [other.id, 1]
        - loose:
            references: 1
        - empty: null
        - {}
        - "plain"
  - bare: true
  - "text"
  - {}
`,
        [join(dir, "other.yaml")]: "types:\n  - other:\n      fields: []\n",
        [join(dir, "nested", "keep")]: "",
        [join(dir, "settings.yaml")]: `modules:
  odd:
    files: [odd.yaml, missing.yaml, nested]
  other:
    files: [other.yaml]
`,
      }),
      dir,
    );
    expect(modules.find((module) => module.name === "odd")?.dependsOn).toEqual(["other"]);
    expect(modules.find((module) => module.name === "odd")?.files).toEqual(["nested", "odd.yaml"]);

    const shapeless = await discoverModules(
      tree({
        [join("shapeless", "types.yaml")]: "types: not-a-list\n",
        [join("shapeless", "odd.yaml")]: "types: []\n",
        [join("shapeless", "settings.yaml")]: "modules:\n  odd:\n    files: [odd.yaml]\n",
      }),
      "shapeless",
    );
    expect(shapeless.find((module) => module.name === "root")?.dependsOn).toEqual([]);
  });

  it("honours settings.yaml modules overrides and reports a cycle", async () => {
    const dir = "app";
    const modules = await discoverModules(
      tree({
        [join(dir, "types.yaml")]: "types: []\n",
        [join(dir, "odd.yaml")]: `types:
  - odd:
      fields:
        - other_id:
            references: [other.id]
`,
        [join(dir, "other.yaml")]: "types:\n  - other:\n      fields: []\n",
        [join(dir, "settings.yaml")]: `settings:
  modules:
    odd:
      files: [odd.yaml]
      depends_on: [other]
    other:
      files: [other.yaml]
      depends_on: [odd]
`,
      }),
      dir,
    );
    expect(modules.find((module) => module.name === "odd")?.dependsOn).toEqual(["other"]);
    expect(() => moduleOrder(modules)).toThrow(/module dependency cycle: odd -> other -> odd/);
  });

  it("rejects a depends_on name that is not a module", async () => {
    const dir = "app";
    const modules = await discoverModules(
      tree({
        [join(dir, "types.yaml")]: "types: []\n",
        [join(dir, "settings.yaml")]: `modules:
  root:
    depends_on: [missing]
`,
      }),
      dir,
    );
    expect(() => moduleOrder(modules)).toThrow(/unknown module missing/);
    expect(moduleOrder([{ name: "solo", files: ["solo.yaml"], dependsOn: [] }])).toEqual(["solo"]);
  });

  it("keeps an override module that has no types file", async () => {
    const dir = "app";
    const modules = await discoverModules(
      tree({
        [join(dir, "types.yaml")]: "types: []\n",
        [join(dir, "notes_datasource_seeds.yaml")]: "seeds: []\n",
        [join(dir, "settings.yaml")]: `modules:
  notes:
    files: [notes_datasource_seeds.yaml]
`,
      }),
      dir,
    );
    expect(modules.find((module) => module.name === "notes")?.dependsOn).toEqual([]);
  });

  it("discovers the same modules from flat files and module folders", async () => {
    const flat = await discoverModules(
      tree({
        [join("flat", "types.yaml")]: "includes:\n  - file: identity.yaml\n  - file: applications.yaml\ntypes: []\n",
        [join("flat", "identity.yaml")]: "types:\n  - user:\n      fields:\n        - id:\n            type: integer\n",
        [join("flat", "identity_datasource.yaml")]: "types: []\n",
        [join("flat", "identity_datasource_seeds.yaml")]: "seeds: []\n",
        [join("flat", "identity_services.yaml")]: "services: []\n",
        [join("flat", "applications.yaml")]: `types:
  - application:
      fields:
        - owner_id:
            references: user.id
`,
        [join("flat", "datasource.yaml")]: "types: []\n",
      }),
      "flat",
    );
    const folder = await discoverModules(
      tree({
        [join("folder", "types.yaml")]:
          "includes:\n  - file: identity/types.yaml\n  - file: applications/types.yaml\ntypes: []\n",
        [join("folder", "identity", "types.yaml")]: "includes:\n  - file: extra.yaml\ntypes:\n  - user:\n      fields:\n        - id:\n            type: integer\n",
        [join("folder", "identity", "extra.yaml")]: "types: []\n",
        [join("folder", "identity", "datasource.yaml")]: "types: []\n",
        [join("folder", "identity", "datasource_seeds.yaml")]: "seeds: []\n",
        [join("folder", "identity", "services.yaml")]: "services: []\n",
        [join("folder", "identity", "datasource.sqlite.yaml")]: "types: []\n",
        [join("folder", "identity", "ignore.yaml")]: "ignore-types: []\n",
        [join("folder", "applications", "types.yaml")]: `includes:
  - file: ../base.yaml
types:
  - application:
      fields:
        - owner_id:
            references: user.id
`,
        [join("folder", "base.yaml")]: "types: []\n",
        [join("folder", "datasource.yaml")]: "types: []\n",
      }),
      "folder",
    );
    expect(folder.map((module) => module.name).sort()).toEqual(flat.map((module) => module.name).sort());
    expect(folder.find((module) => module.name === "applications")?.dependsOn).toEqual(["identity"]);
    expect(flat.find((module) => module.name === "applications")?.dependsOn).toEqual(["identity"]);
    expect(folder.find((module) => module.name === "identity")?.files).toEqual([
      "identity/datasource.sqlite.yaml",
      "identity/datasource.yaml",
      "identity/datasource_seeds.yaml",
      "identity/extra.yaml",
      "identity/services.yaml",
      "identity/types.yaml",
    ]);
    expect(folder.find((module) => module.name === "root")?.files).toEqual(["datasource.yaml", "types.yaml"]);
    expect(flat.find((module) => module.name === "identity")?.files).toEqual([
      "identity.yaml",
      "identity_datasource.yaml",
      "identity_datasource_seeds.yaml",
      "identity_services.yaml",
    ]);
  });

  it("keeps override file lists that name module-folder paths", async () => {
    const modules = await discoverModules(
      tree({
        [join("app", "types.yaml")]: "types: []\n",
        [join("app", "notes", "datasource_seeds.yaml")]: "seeds: []\n",
        [join("app", "settings.yaml")]: "modules:\n  notes:\n    files: [notes/datasource_seeds.yaml]\n",
      }),
      "app",
    );
    expect(modules.find((module) => module.name === "notes")?.files).toEqual(["notes/datasource_seeds.yaml"]);
  });

  it("treats a versions directory as module layout and a flat chain as legacy", async () => {
    expect(await usesModuleVersions(tree({ [join("app", "versions", "root", "keep")]: "" }), "app")).toBe(true);
    expect(
      await usesModuleVersions(tree({ [join("app", "version-20261016T000000Z-001", "diff.yaml")]: "x" }), "app"),
    ).toBe(false);
    expect(await usesModuleVersions(tree({ [join("app", "types.yaml")]: "types: []\n" }), "app")).toBe(false);
    expect(
      await usesModuleVersions(
        tree({
          [join("app", "types.yaml")]: "includes:\n  - file: identity.yaml\ntypes: []\n",
          [join("app", "identity.yaml")]: "types: []\n",
        }),
        "app",
      ),
    ).toBe(true);
    expect(await usesModuleVersions(tree({}), "missing")).toBe(false);
  });
});
