import { parse as parseYaml } from "yaml";
import { createCasingStrategy, type ICasingStrategy } from "@deterministic-code/generators-common/casing-strategy";
import { fill } from "@deterministic-code/generators-common/fill";
import { content, type GenerateEntry } from "@deterministic-code/generators-common/generate-entry";
import { Paths, type TypeKind } from "@deterministic-code/generators-common/paths";
import { identityColumns, typeHasTag } from "@deterministic-code/generators-common/spec-types";
import { DeterministicParser } from "@deterministic-code/deterministic-generators-common/parser";
import type { DatasourceTable, IDeterministic, Type } from "@deterministic-code/deterministic-generators-common/parser";
import { caseDirectories } from "./casing.ts";
import { crudMethod, storedProceduresEnabled } from "./crud-method.ts";
import { crudMethodSource, type CrudSourceLang, type OptimisticConcurrency } from "./crud-service-source.ts";
import {
  CREATE_INPUT_TAG,
  createInputBound,
  createInputColumns,
  requireEngineCreateDefaults,
  tableOf,
} from "./createInput.ts";
import type { GenerateRequest } from "./GenerateRequest.ts";
import { planRepositories } from "./RepositoryPlan.ts";
import { serviceTmpl as csharpServiceTmpl } from "./templates/csharp.ts";
import { modTmpl, serviceTmpl as rustServiceTmpl } from "./templates/rust.ts";
import { serviceTmpl as typescriptServiceTmpl } from "./templates/typescript.ts";

const CRUD_SERVICE_TAG = "crud_service";
const CUSTOM_SERVICE_TAG = "custom_service";

type MethodOption = { name: string; value: string };

type ServiceMethod = { name: string; input: string; output: string; createModel?: string; options: MethodOption[] };

const OCC_OPTION = "optimistic_concurrency";
const CREATE_MODEL_OPTION = "create_model";

type AuthoredService = {
  name: string;
  tags: string[];
  types: string[];
  methods: ServiceMethod[];
};

const csharpNatives: Record<string, string> = {
  integer: "long",
  biginteger: "long",
  uuid: "Guid",
  boolean: "bool",
  datetime: "DateTime",
};
const rustNatives: Record<string, string> = {
  integer: "i32",
  biginteger: "i64",
  string: "String",
  uuid: "Uuid",
  boolean: "bool",
};
const typescriptNatives: Record<string, string> = { integer: "number", biginteger: "number", uuid: "string" };

const natives: Record<CrudSourceLang, (specType: string) => string> = {
  csharp: (type) => csharpNatives[type] ?? type,
  rust: (type) => rustNatives[type] ?? type,
  typescript: (type) => typescriptNatives[type] ?? type,
};

const ext: Record<CrudSourceLang, string> = {
  csharp: "cs",
  rust: "rs",
  typescript: "ts",
};

const strings = (value: unknown): string[] =>
  Array.isArray(value) ? value.filter((item): item is string => typeof item === "string") : [];

const parseMethodOptions = (methodName: string, raw: unknown): MethodOption[] => {
  if (raw === undefined) return [];
  if (!Array.isArray(raw)) throw new Error(`${methodName}: options must be a list of { name, value }`);
  const options: MethodOption[] = [];
  const seen = new Set<string>();
  for (const entry of raw) {
    if (entry === null || typeof entry !== "object") {
      throw new Error(`${methodName}: options must be a list of { name, value }`);
    }
    const rec = entry as Record<string, unknown>;
    if (typeof rec.name !== "string" || typeof rec.value !== "string") {
      throw new Error(`${methodName}: options must be a list of { name, value }`);
    }
    if (seen.has(rec.name)) throw new Error(`${methodName}: duplicate option '${rec.name}'`);
    seen.add(rec.name);
    options.push({ name: rec.name, value: rec.value });
  }
  return options;
};

const parseServicesYaml = (text: string | undefined): AuthoredService[] => {
  if (text === undefined || text.trim() === "") return [];
  const root = parseYaml(text) as { services?: unknown };
  if (!Array.isArray(root.services)) return [];
  return root.services.flatMap((entry) => {
    if (entry === null || typeof entry !== "object") return [];
    const name = Object.keys(entry as object)[0];
    if (name === undefined) return [];
    const body = (entry as Record<string, unknown>)[name];
    if (body === null || typeof body !== "object") return [];
    const rec = body as Record<string, unknown>;
    const methodsRaw = rec.methods;
    const methods: ServiceMethod[] = [];
    if (Array.isArray(methodsRaw)) {
      for (const method of methodsRaw) {
        if (method === null || typeof method !== "object") continue;
        const methodName = Object.keys(method as object)[0];
        if (methodName === undefined) continue;
        const methodBody = (method as Record<string, unknown>)[methodName];
        if (methodBody === null || typeof methodBody !== "object") continue;
        const fields = methodBody as Record<string, unknown>;
        if (fields.create_model !== undefined) {
          throw new Error(`${methodName}: create_model is an option`);
        }
        const options = parseMethodOptions(methodName, fields.options);
        const createModelOption = options.find((item) => item.name === CREATE_MODEL_OPTION);
        methods.push({
          name: methodName,
          input: typeof fields.input === "string" ? fields.input : "",
          output: typeof fields.output === "string" ? fields.output : "",
          createModel: createModelOption?.value,
          options: options.filter((item) => item.name !== CREATE_MODEL_OPTION),
        });
      }
    }
    return [
      {
        name,
        tags: strings(rec.tags),
        types: strings(rec.types),
        methods,
      },
    ];
  });
};

const kindOf = (svc: AuthoredService): "crud" | "skip" => {
  const crud = svc.tags.includes(CRUD_SERVICE_TAG);
  const custom = svc.tags.includes(CUSTOM_SERVICE_TAG);
  if (crud && custom) throw new Error(`service '${svc.name}' has both ${CRUD_SERVICE_TAG} and ${CUSTOM_SERVICE_TAG}`);
  if (crud) return "crud";
  if (custom) return "skip";
  throw new Error(`service '${svc.name}': no generator for tags [${svc.tags.join(", ")}]`);
};

const ident = (stem: string): string => (/^[A-Za-z_][A-Za-z0-9_]*$/.test(stem) ? stem : stem.replaceAll("-", "_"));

const mod = (stem: string): Record<string, unknown> => {
  const name = ident(stem);
  return { stem, ident: name, path: name === stem ? undefined : {} };
};

const typeHome = (bound: Type): TypeKind => (typeHasTag(bound, "view_type") ? "view" : "datasource");

const concurrencyToken = (
  method: ServiceMethod,
  parsed: ReturnType<typeof crudMethod>,
  bound: Type,
  table: DatasourceTable | undefined,
  convertFields: (name: string) => string,
): OptimisticConcurrency | undefined => {
  const option = method.options.find((item) => item.name === OCC_OPTION);
  if (option === undefined) return undefined;
  if (!parsed.itemKeyed || (parsed.verb !== "update" && parsed.verb !== "delete")) {
    throw new Error(`${method.name}: ${OCC_OPTION} is only for update_by and delete_by`);
  }
  const field = bound.fields.find((item) => item.name === option.value);
  if (field === undefined) throw new Error(`${method.name}: field '${option.value}' missing on ${bound.name}`);
  return {
    property: convertFields(field.name),
    increment: field.type === "integer",
    ids: identityColumns(bound, table).map(convertFields),
  };
};

const emit = (
  dialect: CrudSourceLang,
  svc: AuthoredService,
  bound: Type,
  createView: Type | undefined,
  createFields: string[],
  casing: ICasingStrategy,
  settings: Record<string, string>,
  table: DatasourceTable | undefined,
  readColumns: string[] | undefined,
): GenerateEntry => {
  const paths = new Paths();
  const typeName = casing.convertTypes(paths.typeStem(bound.name));
  const className = casing.convertTypes(`${svc.name}_service`);
  const procedures = storedProceduresEnabled(settings);
  const createTypeName =
    createView === undefined ? undefined : casing.convertTypes(paths.typeStem(createView.name));
  const createType = createView === undefined ? undefined : {};
  const convertFields = (name: string) => casing.convertFields(name);
  const methods = svc.methods.map((method) => {
    const parsed = crudMethod(method, bound);
    const token = concurrencyToken(method, parsed, bound, table, convertFields);
    return {
      token,
      body: crudMethodSource({
        lang: dialect,
        parsed,
        bound,
        serviceName: svc.name,
        typeName,
        methodName: casing.convertFields(method.name),
        convertFields,
        toNative: natives[dialect],
        procedures,
        createTypeName,
        createFields,
        optimisticConcurrency: token,
        readColumns,
      }),
    };
  });
  const stem = casing.convertFileName(`${svc.name}_service`);
  const createImport =
    createView === undefined
      ? undefined
      : `../${caseDirectories(paths.typesDir("view"), casing)}/${casing.convertFileName(paths.typeStem(createView.name))}`;
  const optimisticConcurrency = methods.some((method) => method.token !== undefined) ? {} : undefined;
  if (dialect === "csharp") {
    return content(
      `${stem}.${ext[dialect]}`,
      fill(csharpServiceTmpl, {
        className,
        typeName,
        typeNamespace: typeHome(bound) === "view" ? "Backend.Types.View" : "Backend.Types.Datasource",
        createType,
        methods,
        optimisticConcurrency,
      }),
    );
  }
  if (dialect === "typescript") {
    const kind = typeHome(bound);
    return content(
      `${stem}.${ext[dialect]}`,
      fill(typescriptServiceTmpl, {
        className,
        typeName,
        typeImport: `../${caseDirectories(paths.typesDir(kind), casing)}/${casing.convertFileName(paths.typeStem(bound.name))}`,
        createType,
        createTypeName,
        createTypeImport: createImport,
        methods,
        optimisticConcurrency,
      }),
    );
  }
  return content(
    `${stem}.${ext[dialect]}`,
    fill(rustServiceTmpl, {
      structName: className,
      typeName,
      createType,
      createTypeName,
      methods,
      optimisticConcurrency,
    }),
  );
};

const readOptional = async (reader: GenerateRequest["reader"], name: string): Promise<string | undefined> => {
  try {
    return await reader.read(name);
  } catch {
    return undefined;
  }
};

const createViewOf = (svc: AuthoredService, typesByName: Map<string, Type>, bound: Type, spec: IDeterministic): Type | undefined => {
  const method = svc.methods.find((item) => item.name === "create");
  if (method === undefined) return undefined;
  if (method.createModel === undefined) throw new Error(`service '${svc.name}' create needs option create_model`);
  const view = typesByName.get(method.createModel);
  if (view === undefined) throw new Error(`service '${svc.name}': unknown type '${method.createModel}'`);
  if (!view.tags.includes(CREATE_INPUT_TAG)) {
    throw new Error(`service '${svc.name}': '${method.createModel}' is not ${CREATE_INPUT_TAG}`);
  }
  const parent = createInputBound(spec, view);
  if (parent.name !== bound.name) {
    throw new Error(`service '${svc.name}': ${view.name} must inherit ${bound.name}`);
  }
  return view;
};

export const generateServices = async (request: GenerateRequest): Promise<GenerateEntry[]> => {
  const spec = await DeterministicParser(request.reader).parse(request.settings);
  const listed = parseServicesYaml(await readOptional(request.reader, "services.yaml"));
  const typesByName = new Map(spec.expandedTypes.map((type) => [type.name, type]));
  const casing = createCasingStrategy(request.dialect, request.settings);
  const readBySpec = new Map(
    planRepositories(spec, request.dialect, request.settings).map((model) => [model.specName, model.readProperties]),
  );
  const entries: GenerateEntry[] = [];
  const rustMods: Record<string, unknown>[] = [];
  for (const svc of listed) {
    if (kindOf(svc) === "skip") continue;
    if (svc.types.length !== 1) throw new Error(`service '${svc.name}' needs exactly one bound type`);
    const boundName = svc.types[0]!;
    const bound = typesByName.get(boundName);
    if (bound === undefined) throw new Error(`service '${svc.name}': unknown type '${boundName}'`);
    const createView = createViewOf(svc, typesByName, bound, spec);
    const viewFields = new Set((createView?.fields ?? []).map((field) => field.name));
    const createFields =
      createView === undefined
        ? []
        : createInputColumns(bound, tableOf(spec, bound))
            .map((field) => field.name)
            .filter((name) => viewFields.has(name));
    if (createView !== undefined) {
      await requireEngineCreateDefaults(request.reader, request.settings, bound, createView);
    }
    entries.push(
      emit(
        request.dialect,
        svc,
        bound,
        createView,
        createFields,
        casing,
        request.settings,
        tableOf(spec, bound),
        readBySpec.get(bound.name),
      ),
    );
    rustMods.push(mod(casing.convertFileName(`${svc.name}_service`)));
  }
  if (request.dialect === "rust") {
    const allowNonSnakeCase = rustMods.some((item) => !/^[a-z][a-z0-9_]*$/.test(String(item.ident))) ? {} : undefined;
    entries.push(content("mod.rs", fill(modTmpl, { mods: rustMods, allowNonSnakeCase })));
  }
  return entries;
};
