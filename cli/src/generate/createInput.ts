import { parse as parseYaml, stringify as stringifyYaml } from "yaml";
import { writeInclusionOf } from "@deterministic-code/datasources-code-generators/sql/common/write-inclusion";
import { identityColumns, persistedColumnFields, typeHasTag } from "@deterministic-code/generators-common/spec-types";
import { DeterministicParser } from "@deterministic-code/deterministic-generators-common/parser";
import type { DatasourceTable, IDeterministic, Type, TypeField } from "@deterministic-code/deterministic-generators-common/parser";
import type { IDeterministicReader } from "@deterministic-code/generators-common/deterministic-reader";
import { engineDatasourceOf, overlayDatasource } from "./datasourceYaml.ts";

export const CREATE_INPUT_TAG = "create_input";

const overlaysOf = (table: DatasourceTable | undefined): Map<string, DatasourceTable["fields"][number]> =>
  new Map((table?.fields ?? []).map((field) => [field.name, field]));

export const tableOf = (spec: IDeterministic, bound: Type): DatasourceTable | undefined =>
  spec.datasource.find((table) => table.name === bound.name);

export const createInputColumns = (bound: Type, table: DatasourceTable | undefined): TypeField[] => {
  const ids = identityColumns(bound, table);
  const overlays = overlaysOf(table);
  return persistedColumnFields(bound).filter(
    (field) => writeInclusionOf(field, ids, overlays.get(field.name)).includeInCreate,
  );
};

export const omittedCreateInputFields = (bound: Type, table: DatasourceTable | undefined): string[] => {
  const keep = new Set(createInputColumns(bound, table).map((field) => field.name));
  return persistedColumnFields(bound)
    .filter((field) => !keep.has(field.name))
    .map((field) => field.name);
};

export const createInputBound = (spec: IDeterministic, view: Type): Type => {
  if (!typeHasTag(view, "view_type")) {
    throw new Error(`${view.name}: ${CREATE_INPUT_TAG} requires view_type`);
  }
  const parentName = view.inherits;
  if (parentName === undefined) throw new Error(`${view.name}: ${CREATE_INPUT_TAG} must inherit a datasource_type`);
  const parent = spec.expandedTypes.find((type) => type.name === parentName) ?? spec.types.find((type) => type.name === parentName);
  if (parent === undefined) throw new Error(`${view.name}: unknown inherit '${parentName}'`);
  if (!typeHasTag(parent, "datasource_type")) {
    throw new Error(`${view.name}: ${CREATE_INPUT_TAG} must inherit a datasource_type`);
  }
  return parent;
};

const dropsOf = (spec: IDeterministic): Map<string, string[]> => {
  const drops = new Map<string, string[]>();
  for (const type of spec.types) {
    if (!typeHasTag(type, CREATE_INPUT_TAG)) continue;
    const bound = createInputBound(spec, type);
    drops.set(type.name, omittedCreateInputFields(bound, tableOf(spec, bound)));
  }
  return drops;
};

const injectRemoveFields = (text: string, drops: Map<string, string[]>): string => {
  const root = parseYaml(text) as { types?: unknown };
  if (!Array.isArray(root.types)) return text;
  let changed = false;
  for (const entry of root.types) {
    if (entry === null || typeof entry !== "object") continue;
    const name = Object.keys(entry as object)[0];
    if (name === undefined) continue;
    const omitted = drops.get(name);
    if (omitted === undefined || omitted.length === 0) continue;
    const body = (entry as Record<string, unknown>)[name];
    if (body === null || typeof body !== "object") continue;
    const rec = body as Record<string, unknown>;
    const existing = Array.isArray(rec.remove_fields)
      ? rec.remove_fields.filter((item): item is string => typeof item === "string")
      : [];
    rec.remove_fields = [...new Set([...existing, ...omitted])];
    changed = true;
  }
  return changed ? stringifyYaml(root) : text;
};

export const withCreateInputDrops = async (
  reader: IDeterministicReader,
  settings: Record<string, string>,
): Promise<IDeterministicReader> => {
  const spec = await DeterministicParser(reader).parse(settings);
  const drops = dropsOf(spec);
  if (drops.size === 0) return reader;
  return {
    read: async (name) => injectRemoveFields(await reader.read(name), drops),
    exists: (name) => reader.exists(name),
  };
};

const initialized = (field: TypeField): boolean => field.hasDefault === true || field.isNullable === true;

export const requireEngineCreateDefaults = async (
  reader: IDeterministicReader,
  settings: Record<string, string>,
  bound: Type,
  input: Type,
): Promise<void> => {
  const spec = await DeterministicParser(reader).parse(settings);
  const parent = spec.expandedTypes.find((type) => type.name === bound.name) ?? bound;
  const inputNames = new Set(createInputColumns(parent, tableOf(spec, parent)).map((field) => field.name));
  const check = (engine: string, engineSpec: IDeterministic): void => {
    const shape = engineSpec.expandedTypes.find((type) => type.name === bound.name) ?? parent;
    for (const field of createInputColumns(shape, tableOf(engineSpec, shape))) {
      if (inputNames.has(field.name) || initialized(field)) continue;
      throw new Error(
        `${engine} create includes '${field.name}' which is not on ${input.name} and has no default`,
      );
    }
  };
  check("default", spec);
  const engines = ["sqlite", "mysql", "postgres", "sqlserver", "oracle"];
  for (const engine of engines) {
    const yaml = await engineDatasourceOf(reader, engine);
    if (yaml === undefined) continue;
    check(engine, await DeterministicParser(overlayDatasource(reader, yaml)).parse(settings));
  }
};
