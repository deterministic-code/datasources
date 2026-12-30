#!/usr/bin/env node
// Blocks agent writes under generated output, SQL migrations, and version diffs.
// Cursor reads { permission }. Claude reads hookSpecificOutput.permissionDecision.
// Copied into the datasources skill as hooks/block-generated.mjs.

import { pathToFileURL } from "node:url";

export const MESSAGE =
  "edit types.yaml, datasource.yaml, datasource_seeds.yaml, or services.yaml, run version, then generate all. If generate output is wrong, report a generator bug";

const EDIT_TOOLS = new Set([
  "Write",
  "StrReplace",
  "Delete",
  "Edit",
  "EditNotebook",
  "MultiEdit",
  "NotebookEdit",
  "ApplyPatch",
]);

const SHELL_TOOLS = new Set(["Shell", "shell", "Bash", "PowerShell"]);

const PATH_KEYS = new Set([
  "path",
  "file_path",
  "filePath",
  "target_file",
  "target_notebook",
  "notebook_path",
]);

const WRITE_ANY = new Set([
  "mv",
  "rm",
  "rmdir",
  "mkdir",
  "touch",
  "truncate",
  "del",
  "md",
  "ri",
  "remove-item",
  "new-item",
  "ni",
  "set-content",
  "sc",
  "add-content",
  "ac",
  "out-file",
  "clear-content",
  "move-item",
]);

const WRITE_DEST = new Set(["cp", "install", "rsync", "ln", "copy-item", "cpi"]);

const PREFIX = new Set(["do", "then", "else", "{", "}", "!", "time", "exec", "if", "elif"]);

const PROTECTED_WORD = /generated|migrations|\.sql|diff\.yaml/i;

const UNRESOLVED = /\$[A-Za-z_{(]|`|\$\(|[*?[]/;

const commandName = (token) => token?.split(/[/\\]/).pop()?.toLowerCase() ?? "";

const posix = (value) => value.replaceAll("\\", "/");

export const isGeneratedPath = (value) => {
  if (typeof value !== "string" || value === "") return false;
  const path = posix(value);
  const parts = path.split("/");
  if (parts.some((part) => part.toLowerCase() === "generated")) return true;
  if (parts.some((part) => part.toLowerCase() === "migrations")) return true;
  if (/(^|\/)src\/generated\.rs$/i.test(path)) return true;
  if (/(^|\/)version-[^/]+\/diff\.yaml$/i.test(path)) return true;
  if (parts.at(-1)?.toLowerCase() === "block-generated.mjs") return true;
  return false;
};

const isHookConfigPath = (value) => {
  if (typeof value !== "string") return false;
  const path = posix(value);
  return path.endsWith("/.claude/settings.json") || path.endsWith(".claude/settings.json")
    || path.endsWith("/.cursor/hooks.json") || path.endsWith(".cursor/hooks.json");
};

const mentionsProtected = (value) => typeof value === "string" && PROTECTED_WORD.test(posix(value));

const unresolved = (value) => typeof value === "string" && UNRESOLVED.test(value);

const joinPath = (dir, value) => {
  if (typeof value !== "string" || value === "") return value;
  const path = posix(value);
  if (path.startsWith("/") || /^[A-Za-z]:/.test(path)) return path;
  if (!dir) return path;
  if (path === "." ) return posix(dir);
  if (path.startsWith("./")) return joinPath(dir, path.slice(2));
  if (path === "..") return posix(dir).replace(/\/?[^/]+$/, "") || ".";
  if (path.startsWith("../")) return joinPath(joinPath(dir, ".."), path.slice(3));
  return `${posix(dir).replace(/\/$/, "")}/${path}`;
};

const pathValues = (value, found = []) => {
  if (Array.isArray(value)) {
    for (const item of value) pathValues(item, found);
    return found;
  }
  if (!value || typeof value !== "object") return found;
  for (const [key, item] of Object.entries(value)) {
    if (PATH_KEYS.has(key) && typeof item === "string") found.push(item);
    else pathValues(item, found);
  }
  return found;
};

const strings = (value, found = []) => {
  if (typeof value === "string") found.push(value);
  else if (Array.isArray(value)) for (const item of value) strings(item, found);
  else if (value && typeof value === "object") for (const item of Object.values(value)) strings(item, found);
  return found;
};

const patchTargets = (value) =>
  strings(value).flatMap((text) => [
    ...[...text.matchAll(/^\*\*\* (?:Update|Add|Delete) File: ?(.+)$/gm)].map((match) => match[1].trim()),
    ...[...text.matchAll(/^diff --git a\/(\S+) b\//gm)].map((match) => match[1]),
  ]);

const splitSegments = (command) => {
  const segments = [];
  let current = "";
  let quote = "";
  for (let i = 0; i < command.length; i++) {
    const char = command[i];
    if (quote) {
      current += char;
      if (char === quote && command[i - 1] !== "\\") quote = "";
      continue;
    }
    if (char === "'" || char === '"') {
      quote = char;
      current += char;
      continue;
    }
    const next = command[i + 1];
    if (char === "\n" || char === ";" || char === "|" || (char === "&" && next === "&")) {
      segments.push(current);
      current = "";
      if ((char === "|" && next === "|") || (char === "&" && next === "&")) i++;
      continue;
    }
    current += char;
  }
  if (current.trim()) segments.push(current);
  return segments.map((segment) => segment.trim()).filter(Boolean);
};

const unparseable = (command) => {
  let quote = "";
  for (let i = 0; i < command.length; i++) {
    const char = command[i];
    if (quote) {
      if (char === quote && command[i - 1] !== "\\") quote = "";
      continue;
    }
    if (char === "'" || char === '"') quote = char;
  }
  return quote !== "";
};

const shellTokens = (segment) => {
  const tokens = [];
  let current = "";
  let quote = "";
  const stripped = segment.replace(/(^|[^>&])>{1,2}\s*(?:"[^"]*"|'[^']*'|\S+)/g, "$1 ");
  for (const char of stripped) {
    if (quote) {
      if (char === quote) quote = "";
      else current += char;
      continue;
    }
    if (char === "'" || char === '"') {
      quote = char;
      continue;
    }
    if (/\s/.test(char)) {
      if (current) tokens.push(current);
      current = "";
      continue;
    }
    current += char;
  }
  if (current) tokens.push(current);
  return tokens;
};

const redirectTargets = (segment) =>
  [...segment.matchAll(/(^|[^>&])>{1,2}\s*(?:"([^"]*)"|'([^']*)'|(\S+))/g)].map(
    (match) => match[2] ?? match[3] ?? match[4],
  );

const substitutions = (text) => {
  const found = [];
  let quote = "";
  for (let i = 0; i < text.length; i++) {
    const char = text[i];
    if (quote === "'") {
      if (char === "'") quote = "";
      continue;
    }
    if (quote === '"') {
      if (char === '"' && text[i - 1] !== "\\") quote = "";
    } else if (char === "'" || char === '"') {
      quote = char;
      continue;
    }
    if (quote === "'") continue;
    if (char === "`") {
      const end = text.indexOf("`", i + 1);
      if (end < 0) return null;
      found.push(text.slice(i + 1, end));
      i = end;
      continue;
    }
    if (char === "$" && text[i + 1] === "(") {
      let depth = 1;
      let j = i + 2;
      while (j < text.length && depth) {
        if (text[j] === "(") depth++;
        else if (text[j] === ")") depth--;
        j++;
      }
      if (depth) return null;
      found.push(text.slice(i + 2, j - 1));
      i = j - 1;
    }
  }
  return found;
};

const isCli = (segment) => {
  const tokens = shellTokens(segment);
  const start = tokens.findIndex((token) => !/^[A-Za-z_][A-Za-z0-9_]*=/.test(token));
  if (start < 0) return false;
  const joined = tokens.slice(start).join(" ");
  return (
    (/\bdatasources-cli\b/.test(joined) &&
      /\b(generate|setup|add|remove|version|migrations|hooks)\b/.test(joined)) ||
    /\bnpm\s+run\s+(cli|setup)\b/.test(joined)
  );
};

const inplace = (segment) =>
  (/\bsed\b/.test(segment) && /(^|\s)--in-place|(^|\s)-[A-Za-z]*i\b/.test(segment)) ||
  (/\bperl\b/.test(segment) && /(^|\s)-[A-Za-z]*i/.test(segment));

const skipPrefixes = (tokens) => {
  let i = 0;
  while (i < tokens.length) {
    const name = commandName(tokens[i]);
    if (PREFIX.has(name) || name === "function" || /\(\)$/.test(tokens[i])) {
      i++;
      continue;
    }
    break;
  }
  return tokens.slice(i);
};

const gitCwd = (args) => {
  const index = args.findIndex((token) => token === "-C");
  if (index < 0) return "";
  return args[index + 1] ?? "";
};

const writeTargets = (segment, dir) => {
  const targets = [
    ...redirectTargets(segment),
    ...(() => {
      const of = segment.match(/\bof=(?:"([^"]*)"|'([^']*)'|(\S+))/);
      return of ? [of[1] ?? of[2] ?? of[3] ?? ""] : [];
    })(),
  ];
  const tokens = skipPrefixes(shellTokens(segment));
  if (/\btee\b/.test(segment)) targets.push(...tokens.filter((token) => token !== "--" && !token.startsWith("-")));
  const start = tokens.findIndex((token) => !/^[A-Za-z_][A-Za-z0-9_]*=/.test(token));
  if (start >= 0) {
    let name = commandName(tokens[start]);
    let args = tokens.slice(start + 1);
    if (name === "sudo") {
      const rest = args.filter((token) => !token.startsWith("-"));
      name = commandName(rest[0] ?? "");
      args = rest.slice(1);
    }
    const paths = args.filter((token) => token !== "--" && !token.startsWith("-"));
    if (WRITE_ANY.has(name) || name === "dd") targets.push(...paths);
    if (WRITE_DEST.has(name)) {
      const targetFlag = args.findIndex(
        (token) => token === "-t" || token === "--target-directory" || token.startsWith("--target-directory="),
      );
      if (targetFlag >= 0) {
        const flag = args[targetFlag];
        const value = flag.includes("=") ? flag.slice(flag.indexOf("=") + 1) : args[targetFlag + 1];
        if (value) targets.push(value);
      } else if (paths.length) targets.push(paths.at(-1) ?? "");
    }
    if (name === "git") {
      const extra = gitCwd(args);
      if (extra) targets.push(extra);
    }
  }
  return targets.map((target) => joinPath(dir, target));
};

const segmentWrites = (segment, dir, command) => {
  const targets = writeTargets(segment, dir);
  if (targets.some(isGeneratedPath)) return true;
  if (targets.some(unresolved) && mentionsProtected(command)) return true;
  const tokens = skipPrefixes(shellTokens(segment));
  if (/\btee\b/.test(segment) && tokens.some((token) => isGeneratedPath(joinPath(dir, token)))) return true;
  if (isCli(segment)) return false;
  if (inplace(segment) && mentionsProtected(segment)) return true;
  if (/\bgit\s+(checkout|restore|clean|reset|apply|am)\b/.test(segment) && mentionsProtected(segment))
    return true;
  if (
    /\b(python3?|node|ruby|deno|bun)\b/.test(segment) &&
    /writeFile|write_text|write_bytes|\.write\s*\(|['"]w['"]/.test(segment) &&
    mentionsProtected(segment)
  )
    return true;
  if (/\bfind\b/.test(segment) && /-(delete|exec)\b/.test(segment) && mentionsProtected(segment))
    return true;
  return false;
};

const nextDir = (dir, stack, segment) => {
  const tokens = skipPrefixes(shellTokens(segment));
  const start = tokens.findIndex((token) => !/^[A-Za-z_][A-Za-z0-9_]*=/.test(token));
  if (start < 0) return dir;
  const name = commandName(tokens[start]);
  const args = tokens.slice(start + 1).filter((token) => token !== "--" && !token.startsWith("-"));
  if (name === "cd" || name === "pushd") {
    const next = joinPath(dir, args[0] ?? dir);
    if (name === "pushd") stack.push(dir);
    return next;
  }
  if (name === "popd") return stack.pop() ?? dir;
  return dir;
};

export const shellWritesGenerated = (command, cwd = "") => {
  if (typeof command !== "string" || command.trim() === "") return false;
  if (unparseable(command)) return true;
  const nested = substitutions(command);
  if (nested === null) return true;
  if (nested.some((item) => shellWritesGenerated(item, cwd))) return true;
  let dir = cwd;
  const stack = [];
  for (const segment of splitSegments(command)) {
    if (segmentWrites(segment, dir, command)) return true;
    dir = nextDir(dir, stack, segment);
  }
  return false;
};

const inputOf = (data) => {
  const input = data.tool_input ?? {};
  if (typeof input !== "string") return input;
  return JSON.parse(input);
};

const hookCommandPresent = (text) => typeof text === "string" && text.includes("block-generated.mjs");

const configKeepsHook = (input) => {
  if (typeof input.contents === "string") return hookCommandPresent(input.contents);
  if (typeof input.old_string === "string") {
    if (hookCommandPresent(input.old_string) && !hookCommandPresent(input.new_string ?? "")) return false;
    return true;
  }
  return hookCommandPresent(JSON.stringify(input));
};

const blocksEdit = (tool, input) => {
  const paths = pathValues(input);
  const patched = tool === "ApplyPatch" || tool === "MultiEdit" ? patchTargets(input) : [];
  const all = [...paths, ...patched];
  if (all.some(isGeneratedPath)) return true;
  for (const path of all) {
    if (!isHookConfigPath(path)) continue;
    if (tool === "Delete") return true;
    if (!configKeepsHook(input)) return true;
  }
  return false;
};

export const blocks = (data) => {
  if (!data || typeof data !== "object") return false;
  const tool = String(data.tool_name ?? "");
  const input = inputOf(data);
  if (EDIT_TOOLS.has(tool)) return blocksEdit(tool, input);
  if (SHELL_TOOLS.has(tool) || (tool === "" && typeof data.command === "string")) {
    const command =
      (input && typeof input.command === "string" && input.command) ||
      (typeof data.command === "string" ? data.command : "");
    const cwd =
      (input && typeof input.working_directory === "string" && input.working_directory) ||
      (input && typeof input.cwd === "string" && input.cwd) ||
      (typeof data.cwd === "string" ? data.cwd : "");
    return shellWritesGenerated(command, cwd);
  }
  return false;
};

const respond = (data, deny) => {
  if (typeof data.hook_event_name === "string") {
    if (!deny) return;
    process.stdout.write(
      `${JSON.stringify({
        hookSpecificOutput: {
          hookEventName: "PreToolUse",
          permissionDecision: "deny",
          permissionDecisionReason: MESSAGE,
        },
      })}\n`,
    );
    return;
  }
  process.stdout.write(
    `${JSON.stringify(
      deny
        ? { permission: "deny", user_message: MESSAGE, agent_message: MESSAGE }
        : { permission: "allow" },
    )}\n`,
  );
};

const run = async () => {
  const raw = await new Promise((resolve) => {
    let body = "";
    process.stdin.setEncoding("utf8");
    process.stdin.on("data", (chunk) => {
      body += chunk;
    });
    process.stdin.on("end", () => resolve(body));
  });
  if (!raw.trim()) {
    respond({}, true);
    return;
  }
  let data;
  try {
    data = JSON.parse(raw);
  } catch {
    respond({}, true);
    return;
  }
  try {
    respond(data, blocks(data));
  } catch {
    respond(data, true);
  }
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await run();
