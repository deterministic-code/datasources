import { parse as parseYaml } from "yaml";
import type { IDeterministicReader } from "@deterministic-code/generators-common/deterministic-reader";
import { datasourceEngines } from "./datasourceYaml.ts";

const KNOWN = new Set(["readonly_lookup", "cache_lookup"]);

export type TypeOptions = {
  readonlyLookup: boolean;
  cacheLookup: boolean;
};

const empty = (): TypeOptions => ({ readonlyLookup: false, cacheLookup: false });

export const parseTypeOptions = (text: string): Map<string, TypeOptions> => {
  const root = parseYaml(text) as { types?: unknown };
  if (!Array.isArray(root.types)) return new Map();
  const out = new Map<string, TypeOptions>();
  for (const entry of root.types) {
    if (entry === null || typeof entry !== "object") continue;
    const name = Object.keys(entry as object)[0];
    if (name === undefined) continue;
    const body = (entry as Record<string, unknown>)[name];
    if (body === null || typeof body !== "object") continue;
    const listed = (body as Record<string, unknown>).options;
    if (listed === undefined) continue;
    if (!Array.isArray(listed)) throw new Error(`${name}: options must be a list`);
    const opts = empty();
    for (const item of listed) {
      if (item === null || typeof item !== "object" || Array.isArray(item)) {
        throw new Error(`${name}: option must be a map`);
      }
      const keys = Object.keys(item);
      if (keys.length !== 1) throw new Error(`${name}: option must have one name`);
      const key = keys[0]!;
      if (!KNOWN.has(key)) throw new Error(`${name}: unknown option '${key}'`);
      const value = (item as Record<string, unknown>)[key];
      if (value !== true && value !== false) throw new Error(`${name}: option ${key} must be boolean`);
      if (key === "readonly_lookup") opts.readonlyLookup = value;
      if (key === "cache_lookup") opts.cacheLookup = value;
    }
    out.set(name, opts);
  }
  return out;
};

const includeFiles = (text: string): string[] => {
  const root = parseYaml(text) as { includes?: unknown };
  if (!Array.isArray(root.includes)) return [];
  return root.includes.flatMap((item) => {
    if (item === null) return [];
    if (typeof item !== "object") return [];
    if (!("file" in item)) return [];
    const file = (item as { file: unknown }).file;
    return typeof file === "string" ? [file] : [];
  });
};

const datasourceFiles = (): string[] => [
  "datasource.yaml",
  ...datasourceEngines.map((engine) => `datasource.${engine}.yaml`),
];

const mergeTypeOptions = async (
  reader: IDeterministicReader,
  start: string,
  out: Map<string, TypeOptions>,
): Promise<void> => {
  const queue = [start];
  const seen = new Set<string>();
  while (queue.length > 0) {
    const file = queue.pop()!;
    if (seen.has(file) || !(await reader.exists(file))) continue;
    seen.add(file);
    const text = await reader.read(file);
    for (const [name, opts] of parseTypeOptions(text)) out.set(name, opts);
    queue.push(...includeFiles(text));
  }
};

export const typeOptionsOf = async (reader: IDeterministicReader): Promise<Map<string, TypeOptions>> => {
  const out = new Map<string, TypeOptions>();
  for (const file of datasourceFiles()) await mergeTypeOptions(reader, file, out);
  return out;
};

export const optionsOf = (typeOptions: Map<string, TypeOptions> | undefined, name: string): TypeOptions =>
  typeOptions?.get(name) ?? empty();
