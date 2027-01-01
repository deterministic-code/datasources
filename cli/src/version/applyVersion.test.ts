import { join } from "node:path";
import { parse } from "yaml";
import { describe, expect, it } from "vitest";
import type { Fs } from "../io.ts";
import type { Deps } from "../io.ts";
import { parseArgs } from "../parse.ts";
import type { Prompter } from "../setup.ts";
import { applyVersion } from "./applyVersion.ts";
import type { Json } from "./delta.ts";

const silentPrompt: Prompter = {
  select: async ({ default: def }) => def,
  checkbox: async ({ choices }) => choices.filter((c) => c.checked).map((c) => c.value),
  input: async ({ default: def }) => def,
  confirm: async ({ default: def }) => def,
};

const tree = (
  files: Record<string, string>,
): { files: Record<string, string>; fs: Fs } => {
  const store = { ...files };
  return {
    files: store,
    fs: {
      readFile: async (path) => {
        const text = store[path];
        if (text === undefined) throw new Error("ENOENT");
        return text;
      },
      writeFile: async (path, text) => {
        store[path] = text;
      },
      readdir: async (path) => {
        const prefix = path.endsWith("/") ? path : `${path}/`;
        const names = new Set<string>();
        for (const file of Object.keys(store)) {
          if (!file.startsWith(prefix)) continue;
          const name = file.slice(prefix.length).split("/")[0];
          if (name) names.add(name);
        }
        return [...names];
      },
      unlink: async (path) => {
        delete store[path];
      },
    },
  };
};

const deps = (fs: Fs): Deps & { logs: string[] } => {
  const logs: string[] = [];
  return {
    fs,
    run: async () => undefined,
    log: (line) => logs.push(line),
    err: () => undefined,
    prompt: silentPrompt,
    logs,
  };
};

const types = `types:
  - user:
      fields: []
`;

const typesPinned = `types:
  - user:
      fields: []
  - comment:
      fields:
        - is_pinned:
            type: boolean
`;

describe("applyVersion", () => {
  it("writes added envelopes, then a nested delta, then unchanged", async () => {
    const root = join("app", "deterministic");
    const { files, fs } = tree({ [join(root, "types.yaml")]: types });
    const io = deps(fs);
    const now = () => new Date("2026-10-16T08:34:00.000Z");
    const command = { kind: "version" as const, input: "deterministic", modules: [] };
    const flags = { cwd: "app", languages: [], datasources: [], dryRun: false, yes: false };

    await applyVersion(command, flags, io, now);
    const first = join(root, "version-20261016T083400Z-001", "diff.yaml");
    expect(io.logs).toEqual([first]);
    expect((parse(files[first]!) as { [path: string]: Json })["types.yaml"]).toEqual({
      added: true,
      content: { types: [{ user: { fields: [] } }] },
    });

    files[join(root, "types.yaml")] = typesPinned;
    io.logs.length = 0;
    await applyVersion(command, flags, io, now);
    const second = join(root, "version-20261016T083400Z-002", "diff.yaml");
    expect(io.logs).toEqual([second]);
    expect((parse(files[second]!) as { [path: string]: Json })["types.yaml"]).toEqual({
      types: { added: [{ comment: { fields: [{ is_pinned: { type: "boolean" } }] } }] },
    });

    io.logs.length = 0;
    await applyVersion(command, flags, io, now);
    expect(io.logs).toEqual(["unchanged"]);
    expect(files[join(root, "version-20261016T083400Z-003", "diff.yaml")]).toBeUndefined();
  });

  it("does not snapshot ignore.yaml", async () => {
    const root = join("app", "deterministic");
    const { files, fs } = tree({ [join(root, "types.yaml")]: types });
    const io = deps(fs);
    const now = () => new Date("2026-10-16T08:34:00.000Z");
    const command = { kind: "version" as const, input: "deterministic", modules: [] };
    const flags = { cwd: "app", languages: [], datasources: [], dryRun: false, yes: false };
    await applyVersion(command, flags, io, now);
    files[join(root, "ignore.yaml")] = "ignore-types:\n  - user: all\n";
    io.logs.length = 0;
    await applyVersion(command, flags, io, now);
    expect(io.logs).toEqual(["unchanged"]);
    expect(Object.keys(files).some((path) => path.includes("version-") && files[path]?.includes("ignore.yaml"))).toBe(
      false,
    );
  });

  it("snapshots a change in an included services file", async () => {
    const root = join("app", "deterministic");
    const services = `version: 1.0.0
includes:
  - file: games_services.yaml
services: []
`;
    const games = `version: 1.0.0
services:
  - games:
      tags: [crud_service]
      types: [game]
`;
    const { files, fs } = tree({
      [join(root, "types.yaml")]: types,
      [join(root, "services.yaml")]: services,
      [join(root, "games_services.yaml")]: games,
    });
    const io = deps(fs);
    const now = () => new Date("2026-10-16T08:34:00.000Z");
    const command = { kind: "version" as const, input: "deterministic", modules: [] };
    const flags = { cwd: "app", languages: [], datasources: [], dryRun: false, yes: false };

    await applyVersion(command, flags, io, now);
    const first = join(root, "version-20261016T083400Z-001", "diff.yaml");
    expect(io.logs).toEqual([first]);
    expect(files[first]).toMatch(/games_services\.yaml/);
    expect(files[first]).toMatch(/games:/);

    files[join(root, "games_services.yaml")] = games.replace("games:", "titles:");
    io.logs.length = 0;
    await applyVersion(command, flags, io, now);
    const second = join(root, "version-20261016T083400Z-002", "diff.yaml");
    expect(io.logs).toEqual([second]);
    expect(files[second]).toMatch(/games_services\.yaml/);
    expect(files[second]).toMatch(/titles:/);

    io.logs.length = 0;
    await applyVersion(command, flags, io, now);
    expect(io.logs).toEqual(["unchanged"]);
  });

  it("logs the path on dry-run without writing", async () => {
    const root = join("app", "deterministic");
    const { files, fs } = tree({ [join(root, "types.yaml")]: types });
    const io = deps(fs);
    await applyVersion(
      { kind: "version", input: "deterministic", modules: [] },
      { cwd: "app", dryRun: true, yes: false },
      io,
      () => new Date("2026-10-16T08:34:00.000Z"),
    );
    const path = join(root, "version-20261016T083400Z-001", "diff.yaml");
    expect(io.logs).toEqual([path]);
    expect(files[path]).toBeUndefined();
  });

  it("dispatches from run and skips empty or missing prior diffs", async () => {
    const root = join("app", "deterministic");
    const { files, fs } = tree({
      [join(root, "types.yaml")]: types,
      [join(root, "version-20261016T000000Z-001", "diff.yaml")]: "",
      [join(root, "version-20261016T000000Z-002", "other.yaml")]: "skip",
    });
    const io = deps(fs);
    const parsed = parseArgs(["version", "--cwd", "app"], "app");
    if (parsed.command.kind !== "version") throw new Error(parsed.command.kind);
    await applyVersion(parsed.command, parsed.flags, io);
    expect(io.logs[0]).toMatch(/version-\d{8}T\d{6}Z-003\/diff\.yaml$/);
    expect(files[io.logs[0]!]).toMatch(/added: true/);
  });

  it("uses an absolute input, records removals, and refuses sequence 1000", async () => {
    const root = "/tmp/deterministic-spec";
    const now = () => new Date("2026-10-16T08:34:00.000Z");
    const flags = { cwd: "app", languages: [], datasources: [], dryRun: false, yes: false };
    const { files, fs } = tree({ [join(root, "types.yaml")]: types });
    const io = deps(fs);
    await applyVersion({ kind: "version", input: root, modules: [] }, flags, io, now);
    delete files[join(root, "types.yaml")];
    io.logs.length = 0;
    await applyVersion({ kind: "version", input: root, modules: [] }, flags, io, now);
    expect((parse(files[io.logs[0]!]!) as { [path: string]: Json })["types.yaml"]).toEqual({ removed: true });

    const overflow = deps(
      tree({
        [join(root, "types.yaml")]: types,
        [join(root, "version-20261016T000000Z-999", "diff.yaml")]: "types.yaml:\n  added: true\n  content: {}\n",
      }).fs,
    );
    await expect(applyVersion({ kind: "version", input: root, modules: [] }, flags, overflow, now)).rejects.toThrow(
      /version sequence exceeds 999/,
    );

    const bad = deps(
      tree({
        [join(root, "types.yaml")]: types,
        [join(root, "version-20261016T000000Z-001", "diff.yaml")]: "- not a mapping\n",
      }).fs,
    );
    await expect(applyVersion({ kind: "version", input: root, modules: [] }, flags, bad, now)).rejects.toThrow(/expected a mapping/);
  });

  it("writes a versions/<module> chain only for modules that changed", async () => {
    const root = join("app", "deterministic");
    const types = `version: 1.0.0
includes:
  - file: identity.yaml
  - file: applications.yaml
types: []
`;
    const identity = `version: 1.0.0
types:
  - user:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
`;
    const applications = `version: 1.0.0
types:
  - application:
      tags: [datasource_type]
      fields:
        - owner_id:
            references: user.id
`;
    const { files, fs } = tree({
      [join(root, "types.yaml")]: types,
      [join(root, "identity.yaml")]: identity,
      [join(root, "applications.yaml")]: applications,
    });
    const io = deps(fs);
    const now = () => new Date("2026-10-16T08:34:00.000Z");
    const flags = { cwd: "app", languages: [], datasources: [], dryRun: false, yes: false };
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    expect(io.logs).toEqual([
      join(root, "versions", "identity", "version-20261016T083400Z-001", "diff.yaml"),
      join(root, "versions", "applications", "version-20261016T083400Z-001", "diff.yaml"),
      join(root, "versions", "root", "version-20261016T083400Z-001", "diff.yaml"),
    ]);

    files[join(root, "applications.yaml")] = applications.replace("owner_id", "user_id");
    io.logs.length = 0;
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    expect(io.logs).toEqual([join(root, "versions", "applications", "version-20261016T083400Z-002", "diff.yaml")]);
    expect(files[join(root, "versions", "identity", "version-20261016T083400Z-002", "diff.yaml")]).toBeUndefined();

    io.logs.length = 0;
    await applyVersion({ kind: "version", input: "deterministic", modules: ["identity"] }, flags, io, now);
    expect(io.logs).toEqual(["unchanged"]);

    await expect(
      applyVersion({ kind: "version", input: "deterministic", modules: ["missing"] }, flags, io, now),
    ).rejects.toThrow(/unknown module missing/);

    delete files[join(root, "applications.yaml")];
    io.logs.length = 0;
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    expect(io.logs).toEqual([join(root, "versions", "applications", "version-20261016T083400Z-003", "diff.yaml")]);
    expect(files[io.logs[0]!]).toMatch(/removed: true/);

    files[join(root, "versions", "orphan", "version-20261016T083400Z-001", "diff.yaml")] =
      "gone.yaml:\n  added: true\n  content:\n    types: []\n";
    io.logs.length = 0;
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    expect(io.logs).toEqual([join(root, "versions", "orphan", "version-20261016T083400Z-002", "diff.yaml")]);

    files[join(root, "identity.yaml")] = identity.replace("integer", "string");
    files[join(root, "applications.yaml")] = applications.replace("owner_id", "account_id");
    io.logs.length = 0;
    await applyVersion({ kind: "version", input: "deterministic", modules: ["identity"] }, flags, io, now);
    expect(io.logs).toEqual([
      join(root, "versions", "identity", "version-20261016T083400Z-002", "diff.yaml"),
      join(root, "versions", "applications", "version-20261016T083400Z-004", "diff.yaml"),
    ]);
  });

  it("keeps a legacy flat chain when version-* already exists", async () => {
    const root = join("app", "deterministic");
    const { files, fs } = tree({
      [join(root, "types.yaml")]: `includes:\n  - file: identity.yaml\ntypes: []\n`,
      [join(root, "identity.yaml")]: "types: []\n",
      [join(root, "version-20261016T000000Z-001", "diff.yaml")]: "types.yaml:\n  added: true\n  content:\n    types: []\n",
    });
    const io = deps(fs);
    await applyVersion(
      { kind: "version", input: "deterministic", modules: [] },
      { cwd: "app", dryRun: false, yes: false },
      io,
      () => new Date("2026-10-16T08:34:00.000Z"),
    );
    expect(io.logs[0]).toMatch(/deterministic\/version-20261016T083400Z-002\/diff\.yaml$/);
    expect(files[join(root, "versions", "root", "version-20261016T083400Z-001", "diff.yaml")]).toBeUndefined();
  });

  it("reports each module on dry-run", async () => {
    const root = join("app", "deterministic");
    const { files, fs } = tree({
      [join(root, "types.yaml")]: "includes:\n  - file: identity.yaml\ntypes: []\n",
      [join(root, "identity.yaml")]: "types:\n  - user:\n      fields: []\n",
    });
    const io = deps(fs);
    await applyVersion(
      { kind: "version", input: "deterministic", modules: [] },
      { cwd: "app", dryRun: true, yes: false },
      io,
      () => new Date("2026-10-16T08:34:00.000Z"),
    );
    expect(io.logs.some((line) => line.includes("versions/identity/"))).toBe(true);
    expect(files[join(root, "versions", "identity", "version-20261016T083400Z-001", "diff.yaml")]).toBeUndefined();

    await applyVersion(
      { kind: "version", input: "deterministic", modules: [] },
      { cwd: "app", dryRun: false, yes: false },
      io,
      () => new Date("2026-10-16T08:34:00.000Z"),
    );
    io.logs.length = 0;
    await applyVersion(
      { kind: "version", input: "deterministic", modules: [] },
      { cwd: "app", dryRun: true, yes: false },
      io,
      () => new Date("2026-10-16T08:34:00.000Z"),
    );
    expect(io.logs).toContain("identity: unchanged");
    expect(io.logs).toContain("unchanged");
  });

  it("names a module file that still differs after snapshotting", async () => {
    const root = join("app", "deterministic");
    const { fs } = tree({
      [join(root, "types.yaml")]: "includes:\n  - file: identity.yaml\ntypes: []\n",
      [join(root, "identity.yaml")]: "types:\n  - user:\n      fields: []\n",
      [join(root, "ignore.yaml")]: "ignore-types: []\n",
      [join(root, "settings.yaml")]: `modules:
  identity:
    files: [identity.yaml, ignore.yaml, identity_services.yaml, settings.yaml, routes.yaml, services.yaml, datasource.yaml]
`,
    });
    const io = deps(fs);
    await applyVersion(
      { kind: "version", input: "deterministic", modules: ["identity"] },
      { cwd: "app", dryRun: false, yes: false },
      io,
      () => new Date("2026-10-16T08:34:00.000Z"),
    );
    expect(io.logs.some((line) => line.includes("versions/identity/"))).toBe(true);
    expect(io.logs).toContain("ignore.yaml differs from the frozen version diffs (identity)");
    expect(io.logs).not.toContain("unchanged");
  });

  it("prints unchanged for a module-folder layout, including a second run", async () => {
    const root = join("app", "deterministic");
    const { fs } = tree({
      [join(root, "types.yaml")]: "includes:\n  - file: identity/types.yaml\ntypes: []\n",
      [join(root, "identity", "types.yaml")]: "types:\n  - user:\n      fields: []\n",
      [join(root, "identity", "services.yaml")]: "services: []\n",
      [join(root, "identity", "datasource.yaml")]: "types: []\n",
    });
    const io = deps(fs);
    const flags = { cwd: "app", languages: [], datasources: [], dryRun: false, yes: false };
    const now = () => new Date("2026-10-16T08:34:00.000Z");
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    io.logs.length = 0;
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    expect(io.logs).toEqual(["unchanged"]);
    io.logs.length = 0;
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    expect(io.logs).toEqual(["unchanged"]);
  });

  it("records a flat-to-folder move and leaves the other module unchanged", async () => {
    const root = join("app", "deterministic");
    const identity = "types:\n  - user:\n      fields: []\n";
    const applications = "types:\n  - application:\n      fields: []\n";
    const { files, fs } = tree({
      [join(root, "types.yaml")]: "includes:\n  - file: identity.yaml\n  - file: applications.yaml\ntypes: []\n",
      [join(root, "identity.yaml")]: identity,
      [join(root, "identity_datasource.yaml")]: "types: []\n",
      [join(root, "applications.yaml")]: applications,
    });
    const io = deps(fs);
    const flags = { cwd: "app", languages: [], datasources: [], dryRun: false, yes: false };
    const now = () => new Date("2026-10-16T08:34:00.000Z");
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    delete files[join(root, "identity.yaml")];
    delete files[join(root, "identity_datasource.yaml")];
    files[join(root, "identity", "types.yaml")] = identity;
    files[join(root, "identity", "datasource.yaml")] = "types: []\n";
    files[join(root, "types.yaml")] = "includes:\n  - file: identity/types.yaml\n  - file: applications.yaml\ntypes: []\n";
    io.logs.length = 0;
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    const identityDiff = io.logs.find((line) => line.includes("versions/identity/"));
    expect(identityDiff).toBeDefined();
    expect(files[identityDiff!]).toMatch(/moved_from: identity.yaml/);
    expect(files[identityDiff!]).toMatch(/moved_from: identity_datasource.yaml/);
    expect(files[identityDiff!]).not.toMatch(/removed: true/);
    expect(files[identityDiff!]).not.toMatch(/added: true/);
    expect(io.logs.some((line) => line.includes("versions/applications/"))).toBe(false);
    expect(io.logs.some((line) => line.includes("differs from the frozen"))).toBe(false);
    io.logs.length = 0;
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    expect(io.logs).toEqual(["unchanged"]);
  });

  it("records a folder move that rewrites includes as moved_from plus the include delta", async () => {
    const root = join("app", "deterministic");
    const identity = `includes:
  - file: base.yaml
types:
  - user:
      fields: []
`;
    const identityFolder = `includes:
  - file: ../base.yaml
types:
  - user:
      fields: []
`;
    const services = "services:\n  - users: {}\n";
    const { files, fs } = tree({
      [join(root, "types.yaml")]: "includes:\n  - file: identity.yaml\ntypes: []\n",
      [join(root, "base.yaml")]: "types:\n  - base:\n      fields: []\n",
      [join(root, "identity.yaml")]: identity,
      [join(root, "identity_services.yaml")]: services,
    });
    const io = deps(fs);
    const flags = { cwd: "app", languages: [], datasources: [], dryRun: false, yes: false };
    const now = () => new Date("2026-10-16T08:34:00.000Z");
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    delete files[join(root, "identity.yaml")];
    delete files[join(root, "identity_services.yaml")];
    files[join(root, "identity", "types.yaml")] = identityFolder;
    files[join(root, "identity", "services.yaml")] = services;
    files[join(root, "types.yaml")] = "includes:\n  - file: identity/types.yaml\ntypes: []\n";
    io.logs.length = 0;
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    const identityDiff = files[io.logs.find((line) => line.includes("versions/identity/"))!];
    expect(identityDiff).toMatch(/moved_from: identity.yaml/);
    expect(identityDiff).toMatch(/moved_from: identity_services.yaml/);
    expect(identityDiff).toMatch(/file: \.\.\/base\.yaml/);
    expect(identityDiff).not.toMatch(/removed: true/);
    expect(identityDiff).not.toMatch(/added: true/);
    io.logs.length = 0;
    await applyVersion({ kind: "version", input: "deterministic", modules: [] }, flags, io, now);
    expect(io.logs).toEqual(["unchanged"]);
  });

  it("records a move when only include paths changed and names are not a module role pair", async () => {
    const root = join("app", "deterministic");
    const extra = `includes:
  - file: a.yaml
types:
  - extra:
      fields: []
`;
    const renamed = `includes:
  - file: b.yaml
types:
  - extra:
      fields: []
`;
    const { files, fs } = tree({
      [join(root, "types.yaml")]: "includes:\n  - file: identity.yaml\n  - file: extra.yaml\ntypes: []\n",
      [join(root, "identity.yaml")]: "types:\n  - user:\n      fields: []\n",
      [join(root, "extra.yaml")]: extra,
      [join(root, "settings.yaml")]: `settings:
  modules:
    identity:
      files: [identity.yaml, extra.yaml]
`,
    });
    const io = deps(fs);
    const flags = { cwd: "app", languages: [], datasources: [], dryRun: false, yes: false };
    const now = () => new Date("2026-10-16T08:34:00.000Z");
    await applyVersion({ kind: "version", input: "deterministic", modules: ["identity"] }, flags, io, now);
    delete files[join(root, "extra.yaml")];
    files[join(root, "renamed.yaml")] = renamed;
    files[join(root, "types.yaml")] = "includes:\n  - file: identity.yaml\n  - file: renamed.yaml\ntypes: []\n";
    files[join(root, "settings.yaml")] = `settings:
  modules:
    identity:
      files: [identity.yaml, renamed.yaml]
`;
    io.logs.length = 0;
    await applyVersion({ kind: "version", input: "deterministic", modules: ["identity"] }, flags, io, now);
    const identityDiff = files[io.logs.find((line) => line.includes("versions/identity/"))!];
    expect(identityDiff).toMatch(/moved_from: extra.yaml/);
    expect(identityDiff).toMatch(/file: b\.yaml/);
  });
});
