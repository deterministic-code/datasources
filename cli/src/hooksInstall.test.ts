import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { applyHooksInstall, hookSourceFrom, hookSourcePath } from "./hooksInstall.ts";
import type { Deps, Fs } from "./io.ts";
import { parseArgs, type Flags } from "./parse.ts";

const mem = (files: Record<string, string> = {}): { files: Record<string, string>; fs: Fs } => {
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
      readdir: async () => Object.keys(store),
      unlink: async (path) => {
        delete store[path];
      },
    },
  };
};

const flags = (cwd: string, dryRun = false): Flags => ({
  cwd,
  languages: [],
  datasources: [],
  dryRun,
  yes: true,
  local: false,
});

const io = (fs: Fs): Deps & { logs: string[] } => {
  const logs: string[] = [];
  return {
    fs,
    run: async () => {},
    log: (line) => logs.push(line),
    err: () => {},
    prompt: {
      select: async ({ default: def }) => def,
      checkbox: async ({ choices }) => choices.filter((c) => c.checked).map((c) => c.value),
      input: async ({ default: def }) => def,
      confirm: async ({ default: def }) => def,
    },
    logs,
  };
};

const cwd = "app";
const source = readFileSync(hookSourcePath(), "utf8");

describe("hooks install", () => {
  it("copies the hook and merges cursor and claude configs", async () => {
    const { files, fs } = mem();
    await applyHooksInstall({ kind: "hooks-install" }, flags(cwd), io(fs));
    expect(files[join(cwd, ".cursor/hooks/block-generated.mjs")]).toBe(source);
    const cursor = JSON.parse(files[join(cwd, ".cursor/hooks.json")]);
    expect(cursor.hooks.preToolUse).toEqual([
      { command: "node .cursor/hooks/block-generated.mjs", failClosed: true },
    ]);
    expect(cursor.hooks.beforeShellExecution).toEqual([
      { command: "node .cursor/hooks/block-generated.mjs", failClosed: true },
    ]);
    const claude = JSON.parse(files[join(cwd, ".claude/settings.json")]);
    expect(claude.hooks.PreToolUse[0].matcher).toBe("Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell");
    expect(claude.hooks.PreToolUse[0].hooks[0].command).toBe(
      'node "${CLAUDE_PROJECT_DIR}/.cursor/hooks/block-generated.mjs"',
    );
  });

  it("detects claude when only claude settings exist", async () => {
    const { files, fs } = mem({
      [join(cwd, ".claude/settings.json")]: "{}\n",
    });
    await applyHooksInstall({ kind: "hooks-install" }, flags(cwd), io(fs));
    expect(files[join(cwd, ".claude/hooks/block-generated.mjs")]).toBe(source);
    expect(files[join(cwd, ".cursor/hooks.json")]).toBeUndefined();
  });

  it("keeps an existing claude hook and skips a second run", async () => {
    const existing = {
      hooks: {
        PreToolUse: [{ matcher: "Bash", hooks: [{ type: "command", command: "echo keep" }] }],
      },
    };
    const { files, fs } = mem({
      [join(cwd, ".claude/settings.json")]: `${JSON.stringify(existing, null, 2)}\n`,
    });
    const first = io(fs);
    await applyHooksInstall({ kind: "hooks-install", host: "claude" }, flags(cwd), first);
    const afterFirst = files[join(cwd, ".claude/settings.json")];
    expect(JSON.parse(afterFirst).hooks.PreToolUse[0].hooks[0].command).toBe("echo keep");
    expect(JSON.parse(afterFirst).hooks.PreToolUse).toHaveLength(2);
    await applyHooksInstall({ kind: "hooks-install", host: "claude" }, flags(cwd), io(fs));
    expect(files[join(cwd, ".claude/settings.json")]).toBe(afterFirst);
    expect(files[join(cwd, ".claude/hooks/block-generated.mjs")]).toBe(source);
  });

  it("dry-run writes nothing", async () => {
    const { files, fs } = mem();
    const deps = io(fs);
    await applyHooksInstall({ kind: "hooks-install" }, flags(cwd, true), deps);
    expect(deps.logs.length).toBeGreaterThan(0);
    expect(files[join(cwd, ".cursor/hooks.json")]).toBeUndefined();
  });

  it("host cursor does not write claude settings", async () => {
    const { files, fs } = mem();
    await applyHooksInstall({ kind: "hooks-install", host: "cursor" }, flags(cwd), io(fs));
    expect(files[join(cwd, ".cursor/hooks.json")]).toBeDefined();
    expect(files[join(cwd, ".claude/settings.json")]).toBeUndefined();
    const after = files[join(cwd, ".cursor/hooks.json")];
    await applyHooksInstall({ kind: "hooks-install", host: "cursor" }, flags(cwd), io(fs));
    expect(files[join(cwd, ".cursor/hooks.json")]).toBe(after);
  });

  it("uses only cursor when cursor config already exists", async () => {
    const { files, fs } = mem({
      [join(cwd, ".cursor/hooks.json")]: `${JSON.stringify({ version: 1, hooks: { afterFileEdit: [] } }, null, 2)}\n`,
    });
    await applyHooksInstall({ kind: "hooks-install" }, flags(cwd), io(fs));
    expect(files[join(cwd, ".cursor/hooks.json")]).toMatch(/block-generated/);
    expect(files[join(cwd, ".claude/settings.json")]).toBeUndefined();
  });

  it("host all writes both configs", async () => {
    const { files, fs } = mem();
    await applyHooksInstall({ kind: "hooks-install", host: "all" }, flags(cwd), io(fs));
    expect(files[join(cwd, ".cursor/hooks.json")]).toBeDefined();
    expect(files[join(cwd, ".claude/settings.json")]).toBeDefined();
  });

  it("throws when the bundled hook is missing", () => {
    expect(() => hookSourceFrom([], () => false)).toThrow(/missing block-generated.mjs/);
  });

  it("treats a JSON array as empty config", async () => {
    const { files, fs } = mem({ [join(cwd, ".cursor/hooks.json")]: "[]" });
    await applyHooksInstall({ kind: "hooks-install", host: "cursor" }, flags(cwd), io(fs));
    expect(JSON.parse(files[join(cwd, ".cursor/hooks.json")]).version).toBe(1);
  });

  it("treats JSON null as empty config", async () => {
    const { files, fs } = mem({ [join(cwd, ".cursor/hooks.json")]: "null" });
    await applyHooksInstall({ kind: "hooks-install", host: "cursor" }, flags(cwd), io(fs));
    expect(JSON.parse(files[join(cwd, ".cursor/hooks.json")]).hooks.preToolUse).toHaveLength(1);
  });

  it("detects both hosts when both configs exist", async () => {
    const { files, fs } = mem({
      [join(cwd, ".cursor/hooks.json")]: "{}\n",
      [join(cwd, ".claude/settings.json")]: "{}\n",
    });
    await applyHooksInstall({ kind: "hooks-install" }, flags(cwd), io(fs));
    expect(files[join(cwd, ".cursor/hooks.json")]).toMatch(/block-generated/);
    expect(files[join(cwd, ".claude/settings.json")]).toMatch(/block-generated/);
  });

  it("dry-run logs claude paths only", async () => {
    const deps = io(mem().fs);
    await applyHooksInstall({ kind: "hooks-install", host: "claude" }, flags(cwd, true), deps);
    expect(deps.logs.some((line) => line.includes(".claude"))).toBe(true);
    expect(deps.logs.some((line) => line.includes(".cursor/hooks.json"))).toBe(false);
  });

  it("skips rewriting an identical script", async () => {
    const dest = join(cwd, ".cursor/hooks/block-generated.mjs");
    const { files, fs } = mem({ [dest]: source });
    await applyHooksInstall({ kind: "hooks-install", host: "cursor" }, flags(cwd), io(fs));
    expect(files[dest]).toBe(source);
  });

  it("rejects invalid JSON and leaves the file", async () => {
    const path = join(cwd, ".cursor/hooks.json");
    const { files, fs } = mem({ [path]: "{not json" });
    await expect(applyHooksInstall({ kind: "hooks-install", host: "cursor" }, flags(cwd), io(fs))).rejects.toThrow(
      /not valid JSON/,
    );
    expect(files[path]).toBe("{not json");
  });
});

describe("parse hooks install", () => {
  it("parses host and rejects a bad verb", () => {
    expect(parseArgs(["hooks", "install", "--host", "claude"]).command).toEqual({
      kind: "hooks-install",
      host: "claude",
    });
    expect(parseArgs(["hooks", "install", "--host=all"]).command).toEqual({
      kind: "hooks-install",
      host: "all",
    });
    expect(() => parseArgs(["hooks", "install", "--host", "vim"])).toThrow(/Unknown --host/);
    expect(() => parseArgs(["hooks"])).toThrow(/Usage: datasources hooks install/);
  });
});
