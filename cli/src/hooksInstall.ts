import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { Deps, Fs } from "./io.ts";
import type { Flags, HooksHost, HooksInstallCommand } from "./parse.ts";

const CLAUDE_MATCHER = "Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell";

export const hookSourceFrom = (candidates: string[], exists = existsSync): string => {
  const found = candidates.find((path) => exists(path));
  if (found === undefined) throw new Error("missing block-generated.mjs");
  return found;
};

export const hookSourcePath = (): string => {
  const here = dirname(fileURLToPath(import.meta.url));
  return hookSourceFrom([
    join(here, "hooks/block-generated.mjs"),
    join(here, "../../scripts/hooks/block-generated.mjs"),
  ]);
};

export const isDatasourcesRepo = async (fs: Fs, cwd: string): Promise<boolean> => {
  try {
    await fs.readFile(join(cwd, "scripts/generate-skill.mjs"));
    return true;
  } catch {
    return false;
  }
};

const optional = async (fs: Fs, path: string): Promise<string | undefined> => {
  try {
    return await fs.readFile(path);
  } catch {
    return undefined;
  }
};

const parseJson = (path: string, text: string): unknown => {
  try {
    return JSON.parse(text);
  } catch {
    throw new Error(`${path} is not valid JSON`);
  }
};

const asRecord = (value: unknown): Record<string, unknown> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : {};

const asArray = (value: unknown): unknown[] => (Array.isArray(value) ? value : []);

const cursorCommand = (script: string) => `node ${script}`;

const claudeCommand = (script: string) => `node "\${CLAUDE_PROJECT_DIR}/${script}"`;

const hasCommand = (entries: unknown[], command: string): boolean =>
  entries.some((entry) => asRecord(entry).command === command);

const mergeCursor = (existing: unknown, script: string): Record<string, unknown> => {
  const root = asRecord(existing);
  const hooks = asRecord(root.hooks);
  const command = { command: cursorCommand(script), failClosed: true };
  const merge = (key: string): unknown[] => {
    const list = asArray(hooks[key]);
    return hasCommand(list, command.command) ? list : [...list, command];
  };
  return {
    ...root,
    version: root.version ?? 1,
    hooks: {
      ...hooks,
      preToolUse: merge("preToolUse"),
      beforeShellExecution: merge("beforeShellExecution"),
    },
  };
};

const mergeClaude = (existing: unknown, script: string): Record<string, unknown> => {
  const root = asRecord(existing);
  const hooks = asRecord(root.hooks);
  const pre = asArray(hooks.PreToolUse);
  const command = claudeCommand(script);
  const already = pre.some((entry) => {
    const matcher = asRecord(entry);
    return (
      matcher.matcher === CLAUDE_MATCHER &&
      asArray(matcher.hooks).some((hook) => asRecord(hook).command === command)
    );
  });
  if (already) return { ...root, hooks: { ...hooks, PreToolUse: pre } };
  return {
    ...root,
    hooks: {
      ...hooks,
      PreToolUse: [
        ...pre,
        {
          matcher: CLAUDE_MATCHER,
          hooks: [{ type: "command", command }],
        },
      ],
    },
  };
};

const writeJson = async (fs: Fs, path: string, value: unknown, previous: string | undefined): Promise<boolean> => {
  const text = `${JSON.stringify(value, null, 2)}\n`;
  if (text === previous) return false;
  await fs.writeFile(path, text);
  return true;
};

const detectHosts = async (fs: Fs, cwd: string, host?: HooksHost): Promise<HooksHost[]> => {
  if (host === "claude" || host === "cursor") return [host];
  if (host === "all") return ["cursor", "claude"];
  const claude = (await optional(fs, join(cwd, ".claude/settings.json"))) !== undefined;
  const cursor = (await optional(fs, join(cwd, ".cursor/hooks.json"))) !== undefined;
  if (claude && !cursor) return ["claude"];
  if (cursor && !claude) return ["cursor"];
  return ["cursor", "claude"];
};

const scriptRel = (hosts: HooksHost[]): string =>
  hosts.includes("cursor") ? ".cursor/hooks/block-generated.mjs" : ".claude/hooks/block-generated.mjs";

export const applyHooksInstall = async (
  command: HooksInstallCommand,
  flags: Flags,
  deps: Deps,
): Promise<void> => {
  const hosts = await detectHosts(deps.fs, flags.cwd, command.host);
  const rel = scriptRel(hosts);
  const dest = join(flags.cwd, rel);
  const source = readFileSync(hookSourcePath(), "utf8");
  const cursorPath = join(flags.cwd, ".cursor/hooks.json");
  const claudePath = join(flags.cwd, ".claude/settings.json");
  if (flags.dryRun) {
    deps.log(dest);
    if (hosts.includes("cursor")) deps.log(cursorPath);
    if (hosts.includes("claude")) deps.log(claudePath);
    return;
  }
  const previousScript = await optional(deps.fs, dest);
  if (previousScript !== source) await deps.fs.writeFile(dest, source);
  if (hosts.includes("cursor")) {
    const previous = await optional(deps.fs, cursorPath);
    const merged = mergeCursor(previous === undefined ? {} : parseJson(cursorPath, previous), rel);
    await writeJson(deps.fs, cursorPath, merged, previous);
  }
  if (hosts.includes("claude")) {
    const previous = await optional(deps.fs, claudePath);
    const merged = mergeClaude(previous === undefined ? {} : parseJson(claudePath, previous), rel);
    await writeJson(deps.fs, claudePath, merged, previous);
  }
};
