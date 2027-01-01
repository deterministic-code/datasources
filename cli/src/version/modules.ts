import { basename, dirname, join } from "node:path";
import { parse } from "yaml";
import type { Fs } from "../io.ts";

export type ModuleSpec = {
  name: string;
  files: string[];
  dependsOn: string[];
};

type Include = { file?: string };
type TypesDoc = {
  includes?: Include[];
  types?: unknown;
};
type SettingsDoc = {
  settings?: { modules?: Record<string, { depends_on?: unknown; files?: unknown }> };
  modules?: Record<string, { depends_on?: unknown; files?: unknown }>;
};

const rootNames = [
  "types.yaml",
  "datasource.yaml",
  "datasource_seeds.yaml",
  "services.yaml",
  "settings.yaml",
  "routes.yaml",
] as const;

const engineFile = /^datasource\.[a-z0-9]+\.yaml$/;
const moduleEngine = (stem: string) => new RegExp(`^${stem}_datasource\\.[a-z0-9]+\\.yaml$`);

const readOptional = async (fs: Fs, path: string): Promise<string | undefined> => {
  try {
    return await fs.readFile(path);
  } catch {
    return undefined;
  }
};

const asRecord = (value: unknown): Record<string, unknown> | undefined =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : undefined;

export const posixPath = (path: string): string => path.replaceAll("\\", "/");

export const resolveInclude = (fromFile: string, include: string): string => {
  const spec = posixPath(include);
  if (spec.startsWith("/")) return spec.replace(/^\/+/, "");
  const from = posixPath(fromFile);
  const base = from.includes("/") ? from.slice(0, from.lastIndexOf("/")) : "";
  const joined = base === "" ? spec : `${base}/${spec}`;
  const parts: string[] = [];
  for (const part of joined.split("/")) {
    if (part === "" || part === ".") continue;
    if (part === "..") {
      parts.pop();
      continue;
    }
    parts.push(part);
  }
  return parts.join("/");
};

export const stemOf = (file: string): string => {
  const path = posixPath(file);
  const name = basename(path).replace(/\.yaml$/, "");
  if (name !== "types") return name;
  const parent = basename(dirname(path));
  return parent === "" || parent === "." ? "types" : parent;
};

const siblingNames = (stem: string, listed: string[]): string[] => {
  const wanted = new Set([
    `${stem}.yaml`,
    `${stem}_datasource.yaml`,
    `${stem}_datasource_seeds.yaml`,
    `${stem}_services.yaml`,
  ]);
  return listed.filter((name) => wanted.has(name) || moduleEngine(stem).test(name)).sort();
};

const rootFiles = (listed: string[]): string[] =>
  listed.filter((name) => (rootNames as readonly string[]).includes(name) || engineFile.test(name)).sort();

const folderYaml = (stem: string, listed: string[]): string[] =>
  listed.filter((name) => name.endsWith(".yaml") && name !== "ignore.yaml").map((name) => `${stem}/${name}`).sort();

export const includeFiles = (text: string | undefined): string[] => {
  if (text === undefined) return [];
  const doc = asRecord(parse(text)) as TypesDoc | undefined;
  const includes = Array.isArray(doc?.includes) ? doc.includes : [];
  return includes.flatMap((entry) => {
    const rec = asRecord(entry);
    return rec !== undefined && typeof rec.file === "string" && rec.file.length > 0 ? [rec.file] : [];
  });
};

export const resolvedIncludes = (fromFile: string, text: string | undefined): string[] =>
  includeFiles(text).map((file) => resolveInclude(fromFile, file));

const overrideOf = (text: string | undefined): Record<string, { depends_on?: unknown; files?: unknown }> => {
  if (text === undefined) return {};
  const parsed = parse(text) as SettingsDoc;
  return parsed.settings?.modules ?? parsed.modules ?? {};
};

const stringList = (value: unknown): string[] =>
  Array.isArray(value) ? value.filter((item): item is string => typeof item === "string" && item.length > 0) : [];

const typeEntries = (text: string | undefined): { name: string; refs: string[]; inherits?: string }[] => {
  if (text === undefined) return [];
  const doc = asRecord(parse(text)) as TypesDoc | undefined;
  const types = Array.isArray(doc?.types) ? doc.types : [];
  return types.flatMap((entry) => {
    const rec = asRecord(entry);
    if (rec === undefined) return [];
    const name = Object.keys(rec)[0];
    if (name === undefined) return [];
    const body = asRecord(rec[name]) ?? {};
    const fields = Array.isArray(body.fields) ? body.fields : [];
    const refs = fields.flatMap((field) => {
      const fieldRec = asRecord(field);
      if (fieldRec === undefined) return [];
      const fieldName = Object.keys(fieldRec)[0];
      const spec = fieldName === undefined ? undefined : asRecord(fieldRec[fieldName] ?? null);
      const references = spec?.references;
      if (typeof references === "string") return [references.split(".")[0]!].filter((item) => item.length > 0);
      if (Array.isArray(references))
        return references.flatMap((item) => (typeof item === "string" ? [item.split(".")[0]!] : [])).filter((item) => item.length > 0);
      return [];
    });
    return [{ name, refs, ...(typeof body.inherits === "string" ? { inherits: body.inherits } : {}) }];
  });
};

const typeEntriesDeep = async (fs: Fs, dir: string, file: string, seen: Set<string>): Promise<ReturnType<typeof typeEntries>> => {
  if (seen.has(file)) return [];
  seen.add(file);
  const text = await readOptional(fs, join(dir, file));
  const nested: ReturnType<typeof typeEntries> = [];
  for (const include of resolvedIncludes(file, text)) nested.push(...(await typeEntriesDeep(fs, dir, include, seen)));
  return [...nested, ...typeEntries(text)];
};

const yamlIn = async (fs: Fs, dir: string, stem: string): Promise<string[]> =>
  folderYaml(stem, await fs.readdir(join(dir, stem)).catch(() => [] as string[]));

export const discoverModules = async (fs: Fs, dir: string): Promise<ModuleSpec[]> => {
  const listed = await fs.readdir(dir).catch(() => [] as string[]);
  const yaml = listed.filter((name) => name.endsWith(".yaml") && name !== "ignore.yaml");
  const typesText = await readOptional(fs, join(dir, "types.yaml"));
  const settingsText = await readOptional(fs, join(dir, "settings.yaml"));
  const overrides = overrideOf(settingsText);
  const included = resolvedIncludes("types.yaml", typesText).map((file) => ({ file, stem: stemOf(file) }));
  const names = [...new Set(["root", ...included.map((item) => item.stem), ...Object.keys(overrides)])];
  const folders = new Map<string, string[]>();
  for (const name of names) {
    if (name === "root" || !listed.includes(name)) continue;
    folders.set(name, await yamlIn(fs, dir, name));
  }
  const nestedIn = new Map<string, string[]>();
  for (const [name, files] of folders) {
    const nested: string[] = [];
    for (const file of files) {
      const text = await readOptional(fs, join(dir, file));
      nested.push(...resolvedIncludes(file, text).filter((include) => include.startsWith(`${name}/`)));
    }
    nestedIn.set(name, nested);
  }
  const known = new Set([...yaml, ...listed, ...[...folders.values()].flat()]);
  const filesOf = (name: string): string[] => {
    const extra = stringList(overrides[name]?.files).map((file) => posixPath(file));
    if (extra.length > 0) return extra.filter((file) => known.has(file)).sort();
    if (name === "root") {
      const owned = new Set(included.map((item) => item.file));
      return rootFiles(yaml).filter((file) => !owned.has(file));
    }
    const fromInclude = included.filter((item) => item.stem === name).map((item) => item.file);
    return [...new Set([...fromInclude, ...(folders.get(name) ?? []), ...(nestedIn.get(name) ?? []), ...siblingNames(name, yaml)])].sort();
  };
  const typesFileOf = (name: string): string | undefined => {
    if (name === "root") return "types.yaml";
    return filesOf(name).find((file) => file === `${name}.yaml` || file === `${name}/types.yaml` || stemOf(file) === name);
  };
  const typesOf = async (name: string): Promise<string | undefined> => {
    const typesFile = typesFileOf(name);
    return typesFile === undefined ? undefined : readOptional(fs, join(dir, typesFile));
  };
  const owners = new Map<string, string>();
  const parsed = new Map<string, { name: string; refs: string[]; inherits?: string }[]>();
  for (const name of names) {
    const typesFile = typesFileOf(name);
    const types =
      name === "root" || typesFile === undefined
        ? typeEntries(await typesOf(name))
        : await typeEntriesDeep(fs, dir, typesFile, new Set());
    parsed.set(name, types);
    for (const type of types) owners.set(type.name, name);
  }
  return names
    .filter((name) => filesOf(name).length > 0 || name === "root")
    .map((name) => {
      const derived = new Set<string>();
      for (const type of parsed.get(name)!) {
        for (const ref of [...type.refs, ...(type.inherits === undefined ? [] : [type.inherits])]) {
          const owner = owners.get(ref);
          if (owner !== undefined && owner !== name) derived.add(owner);
        }
      }
      const override = stringList(overrides[name]?.depends_on);
      return {
        name,
        files: filesOf(name),
        dependsOn: (override.length > 0 ? override : [...derived]).sort(),
      };
    });
};

export const moduleOrder = (modules: ModuleSpec[]): string[] => {
  const byName = new Map(modules.map((module) => [module.name, module]));
  const visiting = new Set<string>();
  const visited = new Set<string>();
  const order: string[] = [];
  const walk = (name: string, stack: string[]): void => {
    if (visited.has(name)) return;
    if (visiting.has(name)) throw new Error(`module dependency cycle: ${[...stack, name].join(" -> ")}`);
    visiting.add(name);
    const module = byName.get(name)!;
    for (const dep of module.dependsOn) {
      if (!byName.has(dep)) throw new Error(`module ${name} depends on unknown module ${dep}`);
      walk(dep, [...stack, name]);
    }
    visiting.delete(name);
    visited.add(name);
    order.push(name);
  };
  for (const module of [...modules].sort((a, b) => a.name.localeCompare(b.name))) walk(module.name, []);
  return order;
};

export const usesModuleVersions = async (fs: Fs, dir: string): Promise<boolean> => {
  const names = await fs.readdir(dir).catch(() => [] as string[]);
  if (names.includes("versions")) return true;
  if (names.some((name) => /^version-\d{8}T\d{6}Z-\d{3}$/.test(name))) return false;
  return includeFiles(await readOptional(fs, join(dir, "types.yaml"))).length > 0;
};
