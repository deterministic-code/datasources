import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import type { GenerateEntry } from "@deterministic-code/generators-common/generate-entry";
import { migrateProviders } from "../migrateInit.ts";
import { defaultDatasourceYaml } from "./defaultDatasourceYaml.ts";
import { deterministic } from "./DeterministicProvider.ts";
import type { Dialect } from "./GenerateRequest.ts";
import { settingsFrom } from "./settingsFlat.ts";
import { withStoredProcedures } from "./storedProcedures.ts";

export type DocsGenerateTarget = "types" | "schema" | "repositories" | "services" | "sql";

export type DocsSqlDialect = (typeof migrateProviders)[number];

const sqlDialectByName = Object.fromEntries(migrateProviders.map((name) => [name, name])) as Record<
  string,
  DocsSqlDialect | undefined
>;

const sqlDialectOf = (name: string): DocsSqlDialect => {
  const hit = sqlDialectByName[name];
  if (hit === undefined) throw new Error(`unknown sql dialect ${name}`);
  return hit;
};

export type DocsGenerateFile = { filename: string; contents: string };

const contentsOf = (entry: GenerateEntry): string =>
  entry.kind === "content" ? entry.contents : entry.content;

export const generateFromFiles = async (
  files: Record<string, string>,
  dialect: Dialect,
  target: DocsGenerateTarget,
  sqlDialect = "sqlite",
  storedProcedures = false,
): Promise<DocsGenerateFile[]> => {
  if (files["types.yaml"] === undefined || files["types.yaml"].trim() === "") {
    throw new Error("missing types.yaml");
  }
  const reader = memoryReader({
    "types.yaml": files["types.yaml"],
    "datasource.yaml":
      files["datasource.yaml"] !== undefined && files["datasource.yaml"].trim() !== ""
        ? files["datasource.yaml"]
        : defaultDatasourceYaml,
    ...(files["services.yaml"] !== undefined && files["services.yaml"].trim() !== ""
      ? { "services.yaml": files["services.yaml"] }
      : {}),
  });
  const request = {
    dialect,
    reader,
    settings: withStoredProcedures(settingsFrom(undefined), storedProcedures),
  };
  const generate = {
    types: () => deterministic.generateTypes(request),
    schema: () => deterministic.generateSchema(request),
    repositories: () => deterministic.generateRepositories(request),
    services: () => deterministic.generateServices(request),
    sql: () =>
      deterministic.generateDatasource({
        ...request,
        env: { INSTALLED_PROVIDERS: sqlDialectOf(sqlDialect) },
        cwd: "/",
      }),
  }[target];
  if (generate === undefined) throw new Error(`unknown generate target ${target}`);
  const entries = await generate();
  return entries.map((entry) => ({ filename: entry.filename, contents: contentsOf(entry) }));
};
