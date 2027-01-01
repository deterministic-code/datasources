import { join, relative, resolve } from "node:path";
import { describe, expect, it } from "vitest";
import type { Fs } from "../io.ts";
import { defaultDatasourceYaml, loadSpec } from "./loadSpec.ts";
import { resolveIncludes } from "./resolveIncludes.ts";

const lookup = (files: Record<string, string>, path: string): string | undefined =>
  files[path] ?? files[relative(process.cwd(), resolve(path))];

const mem = (entries: string[], files: Record<string, string>): Fs => ({
  readFile: async (path) => {
    const text = lookup(files, path);
    if (text === undefined) throw new Error("ENOENT");
    return text;
  },
  writeFile: async () => {},
  readdir: async (path) => {
    const prefix = path.endsWith("/") ? path : `${path}/`;
    const nested = [
      ...new Set(
        Object.keys(files).flatMap((file) => (file.startsWith(prefix) ? [file.slice(prefix.length).split("/")[0]!] : [])),
      ),
    ];
    return nested.length > 0 ? nested : entries;
  },
  unlink: async () => {},
});

describe("loadSpec", () => {
  it("passes version diffs into generator input", async () => {
    const dir = "app";
    const path = "version-20261016T000000Z-001/diff.yaml";
    const loaded = await loadSpec(
      mem(["types.yaml", "version-20261016T000000Z-001"], {
        [join(dir, "types.yaml")]: "types: []\n",
        [join(dir, path)]: "types.yaml:\n  added: true\n",
      }),
      dir,
    );
    expect(loaded.files[path]).toMatch(/added: true/);
    expect(loaded.settings["version.diffs"]).toBe(path);
  });

  it("loads ignore.yaml when present", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml", "ignore.yaml"], {
        [join(dir, "types.yaml")]: "types: []\n",
        [join(dir, "ignore.yaml")]: "ignore-types:\n  - note: all\n",
      }),
      dir,
    );
    expect(loaded.files["ignore.yaml"]).toMatch(/note: all/);
  });

  it("loads engine datasource files without copying sqlite onto datasource.yaml", async () => {
    const dir = "app";
    const sqlite = "version: 1.0.0\ntypes: []\n";
    const mysql = "version: 1.0.0\ntypes:\n  - base:\n      fields: []\n";
    const loaded = await loadSpec(
      mem(["types.yaml", "datasource.sqlite.yaml", "datasource.mysql.yaml"], {
        [join(dir, "types.yaml")]: "types: []\n",
        [join(dir, "datasource.sqlite.yaml")]: sqlite,
        [join(dir, "datasource.mysql.yaml")]: mysql,
      }),
      dir,
    );
    expect(loaded.files["datasource.sqlite.yaml"]).toBe(sqlite);
    expect(loaded.files["datasource.mysql.yaml"]).toBe(mysql);
    expect(loaded.files["datasource.sqlite.yaml.authored"]).toBe(sqlite);
    expect(loaded.files["datasource.yaml"]).toBe(defaultDatasourceYaml);
    const listed = mem(["types.yaml"], { [join(dir, "types.yaml")]: "types: []\n" });
    const missingEngine = await loadSpec(
      {
        ...listed,
        readdir: async (path) => [...(await listed.readdir(path)), "datasource.sqlite.yaml"],
      },
      dir,
    );
    expect(missingEngine.files["datasource.sqlite.yaml"]).toBeUndefined();
  });

  it("folds file includes and combine_options into types.yaml", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml"], {
        [join(dir, "types.yaml")]: `version: 1.0.0
includes:
  - file: ../users/types.yaml
    combine_options:
      source:
        remove_types: [base]
        add_fields:
          - type: user
            add_field:
              settings:
                type: settings_map{}
types:
  - extra:
      tags: [datasource_type]
      fields:
        - name:
            type: string
`,
        [join("users", "types.yaml")]: `version: 1.0.0
types:
  - base:
      fields:
        - id:
            type: integer
            is_id: true
  - user:
      tags: [datasource_type]
      inherits: base
      fields:
        - username:
            type: string
`,
      }),
      dir,
    );
    expect(loaded.files["types.yaml"]).not.toMatch(/file:/);
    expect(loaded.files["types.yaml"]).toMatch(/username:/);
    expect(loaded.files["types.yaml"]).toMatch(/settings:/);
    expect(loaded.files["types.yaml"]).toMatch(/extra:/);
    expect(loaded.files["types.yaml"]).not.toMatch(/\n  - base:\n/);
    expect(loaded.files["types.yaml.authored"]).toMatch(/file:/);
  });

  it("keeps a types filter include after folding file includes", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml"], {
        [join(dir, "types.yaml")]: `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
  - file: ../users/types.yaml
types: []
`,
        [join("users", "types.yaml")]: `version: 1.0.0
types:
  - user:
      tags: [datasource_type]
      fields:
        - username:
            type: string
`,
      }),
      dir,
    );
    expect(loaded.files["types.yaml"]).toMatch(/tag == "datasource_type"/);
    expect(loaded.files["types.yaml"]).toMatch(/username:/);
    expect(loaded.files["types.yaml"]).not.toMatch(/file:/);
  });

  it("leaves non-mapping yaml unchanged", async () => {
    expect(await resolveIncludes(mem([], {}), "types.yaml", "[]\n")).toBe("[]\n");
    expect(await resolveIncludes(mem([], {}), "types.yaml", "includes: {}\ntypes: []\n")).toBe(
      "includes: {}\ntypes: []\n",
    );
  });

  it("folds a child that only has a types filter include", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml"], {
        [join(dir, "types.yaml")]: `version: 1.0.0
includes:
  - file: ../users/types.yaml
types: []
`,
        [join("users", "types.yaml")]: `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types:
  - user:
      tags: [datasource_type]
      fields:
        - username:
            type: string
`,
      }),
      dir,
    );
    expect(loaded.files["types.yaml"]).toMatch(/username:/);
  });

  it("folds file includes into datasource_seeds.yaml", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml", "datasource_seeds.yaml", "more.yaml"], {
        [join(dir, "types.yaml")]: "version: 1.0.0\ntypes: []\n",
        [join(dir, "datasource_seeds.yaml")]: `version: 1.0.0
includes:
  - file: more.yaml
seeds:
  - note:
      - id1:
          body: n
`,
        [join(dir, "more.yaml")]: `version: 1.0.0
seeds:
  - user:
      - id1:
          email: a
`,
      }),
      dir,
    );
    expect(loaded.files["datasource_seeds.yaml"]).toMatch(/user:/);
    expect(loaded.files["datasource_seeds.yaml"]).toMatch(/note:/);
    expect(loaded.files["datasource_seeds.yaml"]).not.toMatch(/file:/);
    expect(loaded.files["datasource_seeds.yaml.authored"]).toMatch(/file: more.yaml/);
    expect(loaded.files["datasource_seeds.yaml"].indexOf("user:")).toBeLessThan(
      loaded.files["datasource_seeds.yaml"].indexOf("note:"),
    );
  });

  it("folds file includes into services.yaml", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml", "services.yaml", "games_services.yaml", "identity_services.yaml", "users_services.yaml"], {
        [join(dir, "types.yaml")]: "version: 1.0.0\ntypes: []\n",
        [join(dir, "services.yaml")]: `version: 1.0.0
includes:
  - file: games_services.yaml
  - file: identity_services.yaml
services:
  - notes:
      tags: [crud_service]
      types: [note]
`,
        [join(dir, "games_services.yaml")]: `version: 1.0.0
services:
  - games:
      tags: [crud_service]
      types: [game]
`,
        [join(dir, "identity_services.yaml")]: `version: 1.0.0
includes:
  - file: users_services.yaml
services: []
`,
        [join(dir, "users_services.yaml")]: `version: 1.0.0
services:
  - users:
      tags: [crud_service]
      types: [user]
`,
      }),
      dir,
    );
    const yaml = loaded.files["services.yaml"] ?? "";
    expect(yaml).not.toMatch(/file:/);
    expect(yaml.indexOf("games:")).toBeGreaterThan(-1);
    expect(yaml.indexOf("games:")).toBeLessThan(yaml.indexOf("users:"));
    expect(yaml.indexOf("users:")).toBeLessThan(yaml.indexOf("notes:"));
  });

  it("keeps one shared service when two children include the same file", async () => {
    const dir = "app";
    const child = (name: string) => `version: 1.0.0
includes:
  - file: base_services.yaml
services:
  - ${name}:
      tags: [crud_service]
      types: [${name}]
`;
    const loaded = await loadSpec(
      mem(["types.yaml", "services.yaml", "base_services.yaml", "a.yaml", "b.yaml"], {
        [join(dir, "types.yaml")]: "version: 1.0.0\ntypes: []\n",
        [join(dir, "services.yaml")]: `version: 1.0.0
includes:
  - file: a.yaml
  - file: b.yaml
services: []
`,
        [join(dir, "base_services.yaml")]: `version: 1.0.0
services:
  - base:
      tags: [crud_service]
      types: [base]
`,
        [join(dir, "a.yaml")]: child("a"),
        [join(dir, "b.yaml")]: child("b"),
      }),
      dir,
    );
    const yaml = loaded.files["services.yaml"] ?? "";
    expect(yaml.match(/- base:/g)).toHaveLength(1);
    expect(yaml).toMatch(/- a:/);
    expect(yaml).toMatch(/- b:/);
  });

  it("folds a services file with no version and a non-mapping include", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml", "services.yaml", "bare.yaml", "shaped.yaml", "list.yaml"], {
        [join(dir, "types.yaml")]: "version: 1.0.0\ntypes: []\n",
        [join(dir, "services.yaml")]: `includes:
  - file: bare.yaml
  - file: shaped.yaml
  - file: list.yaml
services:
  - notes:
      tags: [crud_service]
      types: [note]
`,
        [join(dir, "bare.yaml")]: `services:
  - bare:
      tags: [crud_service]
      types: [bare]
`,
        [join(dir, "shaped.yaml")]: "version: 1.0.0\n",
        [join(dir, "list.yaml")]: "[]\n",
      }),
      dir,
    );
    const yaml = loaded.files["services.yaml"] ?? "";
    expect(yaml).toMatch(/version: 1\.0\.0/);
    expect(yaml.indexOf("bare:")).toBeLessThan(yaml.indexOf("notes:"));
  });

  it("omits version when no services document has one", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml", "services.yaml", "bare.yaml"], {
        [join(dir, "types.yaml")]: "version: 1.0.0\ntypes: []\n",
        [join(dir, "services.yaml")]: `includes:
  - file: bare.yaml
services:
  - notes:
      tags: [crud_service]
      types: [note]
`,
        [join(dir, "bare.yaml")]: `services:
  - bare:
      tags: [crud_service]
      types: [bare]
`,
      }),
      dir,
    );
    expect(loaded.files["services.yaml"] ?? "").not.toMatch(/^version:/m);
  });

  it("reports a coded missing include and rethrows other read errors", async () => {
    const dir = "app";
    const services = (file: string) => `version: 1.0.0
includes:
  - file: ${file}
services: []
`;
    const base = {
      [join(dir, "types.yaml")]: "version: 1.0.0\ntypes: []\n",
    };
    const read = (files: Record<string, string>, fail: (path: string) => void): Fs => ({
      readFile: async (path) => {
        fail(path);
        const text = lookup(files, path);
        if (text === undefined) throw new Error("ENOENT");
        return text;
      },
      writeFile: async () => {},
      readdir: async () => ["types.yaml", "services.yaml"],
      unlink: async () => {},
    });
    const coded = {
      ...base,
      [join(dir, "services.yaml")]: services("coded.yaml"),
    };
    await expect(
      loadSpec(
        read(coded, (path) => {
          if (!path.endsWith("coded.yaml")) return;
          const error = new Error("no such file");
          (error as { code: string }).code = "ENOENT";
          throw error;
        }),
        dir,
      ),
    ).rejects.toThrow(/cannot resolve include 'coded.yaml'/);
    const blocked = {
      ...base,
      [join(dir, "services.yaml")]: services("blocked.yaml"),
    };
    await expect(
      loadSpec(
        read(blocked, (path) => {
          if (path.endsWith("blocked.yaml")) throw new Error("EACCES");
        }),
        dir,
      ),
    ).rejects.toThrow("EACCES");
  });

  it("rejects a services include cycle", async () => {
    const dir = "app";
    await expect(
      loadSpec(
        mem(["types.yaml", "services.yaml", "a.yaml"], {
          [join(dir, "types.yaml")]: "version: 1.0.0\ntypes: []\n",
          [join(dir, "services.yaml")]: `version: 1.0.0
includes:
  - file: a.yaml
services: []
`,
          [join(dir, "a.yaml")]: `version: 1.0.0
includes:
  - file: services.yaml
services: []
`,
        }),
        dir,
      ),
    ).rejects.toThrow(/include cycle/);
  });

  it("folds a child seed file that only has a remote include", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml", "datasource_seeds.yaml", "more.yaml"], {
        [join(dir, "types.yaml")]: "version: 1.0.0\ntypes: []\n",
        [join(dir, "datasource_seeds.yaml")]: `version: 1.0.0
includes:
  - file: more.yaml
seeds: []
`,
        [join(dir, "more.yaml")]: `version: 1.0.0
includes:
  - id: saved
seeds:
  - user:
      - id1:
          email: a
`,
      }),
      dir,
    );
    expect(loaded.files["datasource_seeds.yaml"]).toMatch(/user:/);
    expect(loaded.files["datasource_seeds.yaml"]).not.toMatch(/file:/);
  });

  it("loads a diamond include of base.yaml once", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml", "base.yaml", "child.yaml"], {
        [join(dir, "types.yaml")]: `version: 1.0.0
includes:
  - file: base.yaml
  - file: child.yaml
types:
  - extra:
      fields: []
`,
        [join(dir, "base.yaml")]: `version: 1.0.0
types:
  - base:
      fields:
        - id:
            type: integer
            is_id: true
`,
        [join(dir, "child.yaml")]: `version: 1.0.0
includes:
  - file: base.yaml
types:
  - child:
      inherits: base
      fields: []
`,
      }),
      dir,
    );
    expect(loaded.files["types.yaml"].match(/- base:/g)).toHaveLength(1);
    expect(loaded.files["types.yaml"]).toMatch(/child:/);
    expect(loaded.files["types.yaml"]).toMatch(/extra:/);
  });

  it("keeps one base when children remove_types a nested base include", async () => {
    const dir = "app";
    const child = (name: string) => `version: 1.0.0
includes:
  - file: base.yaml
types:
  - ${name}:
      inherits: base
      fields: []
`;
    const loaded = await loadSpec(
      mem(["types.yaml", "base.yaml", "a.yaml", "b.yaml"], {
        [join(dir, "types.yaml")]: `version: 1.0.0
includes:
  - file: base.yaml
  - file: a.yaml
    combine_options:
      source:
        remove_types: [base]
  - file: b.yaml
    combine_options:
      source:
        remove_types: [base]
types:
  - extra:
      inherits: base
      fields: []
`,
        [join(dir, "base.yaml")]: `version: 1.0.0
types:
  - base:
      fields:
        - id:
            type: integer
            is_id: true
`,
        [join(dir, "a.yaml")]: child("a"),
        [join(dir, "b.yaml")]: child("b"),
      }),
      dir,
    );
    expect(loaded.files["types.yaml"].match(/- base:/g)).toHaveLength(1);
    expect(loaded.files["types.yaml"]).toMatch(/- a:/);
    expect(loaded.files["types.yaml"]).toMatch(/- b:/);
    expect(loaded.files["types.yaml"]).toMatch(/extra:/);
  });

  it("keeps one base when two children define the same type identically", async () => {
    const dir = "app";
    const child = (name: string) => `version: 1.0.0
types:
  - base:
      fields:
        - id:
            type: integer
            is_id: true
  - ${name}:
      inherits: base
      fields: []
`;
    const loaded = await loadSpec(
      mem(["types.yaml", "a.yaml", "b.yaml"], {
        [join(dir, "types.yaml")]: `version: 1.0.0
includes:
  - file: a.yaml
  - file: b.yaml
types: []
`,
        [join(dir, "a.yaml")]: child("a"),
        [join(dir, "b.yaml")]: child("b"),
      }),
      dir,
    );
    expect(loaded.files["types.yaml"].match(/- base:/g)).toHaveLength(1);
    expect(loaded.files["types.yaml"]).toMatch(/- a:/);
    expect(loaded.files["types.yaml"]).toMatch(/- b:/);
  });

  it("loads a nested include and skips a missing nested include", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml", "a.yaml", "nested.yaml"], {
        [join(dir, "types.yaml")]: `version: 1.0.0
includes:
  - file: a.yaml
types: []
`,
        [join(dir, "a.yaml")]: `version: 1.0.0
includes:
  - file: nested.yaml
types: []
`,
        [join(dir, "a_datasource.yaml")]: `version: 1.0.0
includes:
  - file: nested.yaml
  - file: gone.yaml
types: []
`,
        [join(dir, "nested.yaml")]: "version: 1.0.0\ntypes: []\n",
      }),
      dir,
    );
    expect(loaded.files["nested.yaml"]).toMatch(/types: \[\]/);
    expect(loaded.files["gone.yaml"]).toBeUndefined();
  });

  it("fails loadSpec when module dependencies cycle", async () => {
    const dir = "app";
    await expect(
      loadSpec(
        mem(["types.yaml", "settings.yaml"], {
          [join(dir, "types.yaml")]: "types: []\n",
          [join(dir, "settings.yaml")]: `settings:
  modules:
    root:
      depends_on: [root]
`,
        }),
        dir,
      ),
    ).rejects.toThrow(/module dependency cycle/);
  });

  it("loads per-module version diffs from versions/", async () => {
    const dir = "app";
    const path = "versions/identity/version-20261016T000000Z-001/diff.yaml";
    const loaded = await loadSpec(
      mem(["types.yaml", "identity.yaml", "versions"], {
        [join(dir, "types.yaml")]: "includes:\n  - file: identity.yaml\ntypes: []\n",
        [join(dir, "identity.yaml")]: "types:\n  - user:\n      fields: []\n",
        [join(dir, path)]: "identity.yaml:\n  added: true\n",
      }),
      dir,
    );
    expect(loaded.files[path]).toMatch(/added: true/);
    expect(loaded.files["identity.yaml"]).toMatch(/user:/);
    expect(loaded.settings["version.diffs"]).toBe(path);
    expect(loaded.settings["version.layout"]).toBe("modules");
    expect(loaded.settings["version.files.identity"]).toBe("identity.yaml");
    const skipped = await loadSpec(
      mem(["types.yaml", "identity.yaml", "versions"], {
        [join(dir, "types.yaml")]: "includes:\n  - file: identity.yaml\ntypes: []\n",
        [join(dir, "identity.yaml")]: "types: []\n",
        [join(dir, "versions/identity/version-20261016T000000Z-001/other.yaml")]: "skip\n",
      }),
      dir,
    );
    expect(skipped.settings["version.diffs"]).toBeUndefined();
  });

  it("loads version diffs when types.yaml includes a module file", async () => {
    const dir = "app";
    const path = "version-20261016T000000Z-001/diff.yaml";
    const types = `version: 1.0.0
includes:
  - file: users.yaml
types: []
`;
    const users = `version: 1.0.0
types:
  - user:
      tags: [datasource_type]
      fields:
        - email:
            type: string
`;
    const loaded = await loadSpec(
      mem(["types.yaml", "users.yaml", "version-20261016T000000Z-001"], {
        [join(dir, "types.yaml")]: types,
        [join(dir, "users.yaml")]: users,
        [join(dir, path)]: `types.yaml:
  added: true
  content:
    version: 1.0.0
    includes:
      - file: users.yaml
    types: []
users.yaml:
  added: true
  content:
    version: 1.0.0
    types:
      - user:
          tags: [datasource_type]
          fields:
            - email:
                type: string
`,
      }),
      dir,
    );
    expect(loaded.files["types.yaml"]).toMatch(/email:/);
    expect(loaded.files["users.yaml"]).toMatch(/email:/);
    expect(loaded.files["types.yaml"]).not.toMatch(/file:/);
    expect(loaded.files["types.yaml.authored"]).toMatch(/file: users.yaml/);
    expect(loaded.files[path]).toMatch(/users\.yaml/);
    expect(loaded.settings["version.diffs"]).toBe(path);
  });

  it("loads an include that resolves outside the spec directory", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml", "identity.yaml"], {
        [join(dir, "types.yaml")]: "includes:\n  - file: identity.yaml\ntypes: []\n",
        [join(dir, "identity.yaml")]: "includes:\n  - file: ../outside.yaml\ntypes: []\n",
        [join("outside.yaml")]: "types:\n  - outside:\n      fields: []\n",
      }),
      dir,
    );
    expect(loaded.files["../outside.yaml"]).toMatch(/outside:/);
  });

  it("loads module-folder files and resolves includes from the including file", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml", "identity", "base.yaml"], {
        [join(dir, "types.yaml")]: "includes:\n  - file: identity/types.yaml\ntypes: []\n",
        [join(dir, "identity", "types.yaml")]: `includes:
  - file: ../base.yaml
types:
  - user:
      fields:
        - id:
            type: integer
`,
        [join(dir, "base.yaml")]: "types:\n  - base:\n      fields: []\n",
        [join(dir, "identity", "datasource.yaml")]: "types: []\n",
      }),
      dir,
    );
    expect(loaded.files["identity/types.yaml"]).toMatch(/user:/);
    expect(loaded.files["base.yaml"]).toMatch(/base:/);
    expect(loaded.files["types.yaml"]).toMatch(/user:/);
    expect(loaded.settings["version.files.identity"]).toBe("identity/datasource.yaml,identity/types.yaml");
  });

  it("skips a version directory without a diff", async () => {
    const dir = "app";
    const loaded = await loadSpec(
      mem(["types.yaml", "version-20261016T000000Z-001"], {
        [join(dir, "types.yaml")]: "types: []\n",
      }),
      dir,
    );
    expect(loaded.settings["version.diffs"]).toBeUndefined();
  });
});
