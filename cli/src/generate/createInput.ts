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
