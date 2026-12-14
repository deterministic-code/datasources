import { parse as parseYaml } from "yaml";
import type { IDeterministic, Type, TypeField } from "@deterministic-code/deterministic-generators-common/parser";
import type { IDeterministicReader } from "@deterministic-code/generators-common/deterministic-reader";

const OUTPUTS = ["types", "schema", "repositories", "services", "datasource"] as const;

export type IgnoreOutput = (typeof OUTPUTS)[number];

export type IgnoreSets = {
  types: Set<string>;
  schema: Set<string>;
  repositories: Set<string>;
  services: Set<string>;
  datasource: Set<string>;
};

const KNOWN = new Set<string>(["all", ...OUTPUTS]);

const empty = (): IgnoreSets => ({
  types: new Set(),
  schema: new Set(),
  repositories: new Set(),
  services: new Set(),
  datasource: new Set(),
});

const isKeyed = (item: unknown): item is Record<string, unknown> =>
  item !== null && typeof item === "object" && !Array.isArray(item) && Object.keys(item).length === 1;

const valuesOf = (name: string, value: unknown): IgnoreOutput[] => {
  const listed = typeof value === "string" ? [value] : value;
  if (!Array.isArray(listed)) throw new Error(`ignore.yaml: ${name} must be a value or a list`);
  const out: IgnoreOutput[] = [];
  for (const item of listed) {
    if (typeof item !== "string") throw new Error(`ignore.yaml: ${name} has a non-string value`);
    if (!KNOWN.has(item)) throw new Error(`ignore.yaml: ${name}: unknown value '${item}'`);
    if (item === "all") out.push(...OUTPUTS);
    else out.push(item as IgnoreOutput);
  }
  return [...new Set(out)];
};

const typeNamesOf = (references: TypeField["references"]): string[] => {
  if (references === undefined) return [];
  if (Array.isArray(references)) {
    if (references.every((item) => item.includes(".")))
      return references.map((item) => item.split(".")[0]!).filter((name) => name.length > 0);
    return references[0].length === 0 ? [] : [references[0]];
  }
  const name = references.split(".")[0]!;
  return name.length === 0 ? [] : [name];
};

const expandViews = (spec: IDeterministic, sets: IgnoreSets): void => {
  for (const type of spec.types) {
    if (!type.tags.includes("view_type")) continue;
    if (type.inherits === undefined || type.inherits === "dictionary") continue;
    for (const output of OUTPUTS) {
      if (sets[output].has(type.inherits)) sets[output].add(type.name);
    }
  }
};

const guardTypesKept = (spec: IDeterministic, ignored: Set<string>): void => {
  if (ignored.size === 0) return;
  for (const type of spec.types) {
    if (ignored.has(type.name)) continue;
    for (const field of type.fields) {
      const names = [field.base, field.type, ...typeNamesOf(field.references)].filter(
        (name): name is string => typeof name === "string" && name.length > 0,
      );
      for (const name of names) {
        if (ignored.has(name) && name !== type.name) {
          throw new Error(`${type.name}.${field.name} depends on ignored type ${name}`);
        }
      }
    }
  }
};

const guardDatasourceFks = (spec: IDeterministic, ignored: Set<string>): void => {
  if (ignored.size === 0) return;
  for (const type of spec.types) {
    if (ignored.has(type.name)) continue;
    for (const field of type.fields) {
      for (const name of typeNamesOf(field.references)) {
        if (ignored.has(name) && name !== type.name) {
          throw new Error(`${type.name} foreign key to ignored table ${name}`);
        }
      }
    }
  }
};

export const parseIgnoreList = (text: string, spec: IDeterministic): IgnoreSets => {
  const root = parseYaml(text);
  if (root === null || root === undefined) return empty();
  if (typeof root !== "object" || Array.isArray(root)) throw new Error("ignore.yaml: expected a mapping");
  const listed = (root as { "ignore-types"?: unknown })["ignore-types"];
  if (listed === undefined) return empty();
  if (!Array.isArray(listed)) throw new Error("ignore.yaml: ignore-types must be a list");
  const known = new Set(spec.types.map((type: Type) => type.name));
  const authored: IgnoreSets = empty();
  for (const entry of listed) {
    if (!isKeyed(entry)) throw new Error("ignore.yaml: each entry must be one type name");
    const name = Object.keys(entry)[0]!;
    if (!known.has(name)) throw new Error(`ignore.yaml: unknown type '${name}'`);
    for (const output of valuesOf(name, entry[name])) authored[output].add(name);
  }
  for (const name of authored.types) {
    if (!authored.repositories.has(name)) {
      throw new Error(`ignore.yaml: ${name}: types ignored while repositories is kept`);
    }
  }
  for (const name of authored.repositories) authored.schema.add(name);
  for (const name of authored.schema) {
    if (!authored.repositories.has(name)) {
      throw new Error(`ignore.yaml: ${name}: schema ignored while repositories is kept`);
    }
  }
  expandViews(spec, authored);
  guardTypesKept(spec, authored.types);
  guardDatasourceFks(spec, authored.datasource);
  return authored;
};

export const ignoreListOf = async (reader: IDeterministicReader, spec: IDeterministic): Promise<IgnoreSets> => {
  if (!(await reader.exists("ignore.yaml"))) return empty();
  return parseIgnoreList(await reader.read("ignore.yaml"), spec);
};
