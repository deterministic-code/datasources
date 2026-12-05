import { parse as parseYaml } from "yaml";
import { createCasingStrategy, type ICasingStrategy } from "@deterministic-code/generators-common/casing-strategy";
import { fill } from "@deterministic-code/generators-common/fill";
import { content, type GenerateEntry } from "@deterministic-code/generators-common/generate-entry";
import { Paths, type TypeKind } from "@deterministic-code/generators-common/paths";
import { typeHasTag } from "@deterministic-code/generators-common/spec-types";
import { DeterministicParser } from "@deterministic-code/deterministic-generators-common/parser";
import type { Type } from "@deterministic-code/deterministic-generators-common/parser";
import { caseDirectories } from "./casing.ts";
import { crudMethod, storedProceduresEnabled } from "./crud-method.ts";
import { crudMethodSource, type CrudSourceLang } from "./crud-service-source.ts";
import type { GenerateRequest } from "./GenerateRequest.ts";
import { serviceTmpl as csharpServiceTmpl } from "./templates/csharp.ts";
import { modTmpl, serviceTmpl as rustServiceTmpl } from "./templates/rust.ts";
import { serviceTmpl as typescriptServiceTmpl } from "./templates/typescript.ts";

const CRUD_SERVICE_TAG = "crud_service";
const CUSTOM_SERVICE_TAG = "custom_service";

type ServiceMethod = { name: string; input: string; output: string };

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
        methods.push({
          name: methodName,
          input: typeof fields.input === "string" ? fields.input : "",
          output: typeof fields.output === "string" ? fields.output : "",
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

const emit = (
  dialect: CrudSourceLang,
  svc: AuthoredService,
  bound: Type,
  casing: ICasingStrategy,
  settings: Record<string, string>,
): GenerateEntry => {
  const typeName = casing.convertTypes(bound.name);
  const className = casing.convertTypes(`${svc.name}_service`);
  const procedures = storedProceduresEnabled(settings);
  const methods = svc.methods.map((method) => ({
    body: crudMethodSource({
      lang: dialect,
      parsed: crudMethod(method, bound),
      bound,
      serviceName: svc.name,
      typeName,
      methodName: casing.convertFields(method.name),
      convertFields: (name) => casing.convertFields(name),
      toNative: natives[dialect],
      procedures,
    }),
  }));
  const stem = casing.convertFileName(`${svc.name}_service`);
  const paths = new Paths();
  if (dialect === "csharp") {
    return content(
      `${stem}.${ext[dialect]}`,
      fill(csharpServiceTmpl, {
        className,
        typeName,
        typeNamespace: typeHome(bound) === "view" ? "Backend.Types.View" : "Backend.Types.Datasource",
        methods,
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
        methods,
      }),
    );
  }
  return content(
    `${stem}.${ext[dialect]}`,
    fill(rustServiceTmpl, {
      structName: className,
      typeName,
      methods,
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

export const generateServices = async (request: GenerateRequest): Promise<GenerateEntry[]> => {
  const spec = await DeterministicParser(request.reader).parse(request.settings);
  const listed = parseServicesYaml(await readOptional(request.reader, "services.yaml"));
  const typesByName = new Map(spec.expandedTypes.map((type) => [type.name, type]));
  const casing = createCasingStrategy(request.dialect, request.settings);
  const entries: GenerateEntry[] = [];
  const rustMods: Record<string, unknown>[] = [];
  for (const svc of listed) {
    if (kindOf(svc) === "skip") continue;
    if (svc.types.length !== 1) throw new Error(`service '${svc.name}' needs exactly one bound type`);
    const boundName = svc.types[0]!;
    const bound = typesByName.get(boundName);
    if (bound === undefined) throw new Error(`service '${svc.name}': unknown type '${boundName}'`);
    entries.push(emit(request.dialect, svc, bound, casing, request.settings));
    rustMods.push(mod(casing.convertFileName(`${svc.name}_service`)));
  }
  if (request.dialect === "rust") {
    const allowNonSnakeCase = rustMods.some((item) => !/^[a-z][a-z0-9_]*$/.test(String(item.ident))) ? {} : undefined;
    entries.push(content("mod.rs", fill(modTmpl, { mods: rustMods, allowNonSnakeCase })));
  }
  return entries;
};
