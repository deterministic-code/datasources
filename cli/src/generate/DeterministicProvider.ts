import type { GenerateContext } from "@deterministic-code/generators-common/generate-context";
import type { GenerateEntry } from "@deterministic-code/generators-common/generate-entry";
import { generateSql } from "@deterministic-code/datasources-code-generators";
import { createCasingStrategy } from "@deterministic-code/generators-common/casing-strategy";
import { Paths } from "@deterministic-code/generators-common/paths";
import { DeterministicParser } from "@deterministic-code/deterministic-generators-common/parser";
import { caseDirectories } from "./casing.ts";
import type { CodeGenerationProvider } from "./CodeGenerationProvider.ts";
import type { Dialect, GenerateRequest } from "./GenerateRequest.ts";
import type { RepositoryModel } from "./RepositoryModel.ts";
import { languageOf } from "./RepositoryGenerator.ts";
import { planRepositories } from "./RepositoryPlan.ts";
import { typeOptionsOf } from "./typeOptions.ts";
import { ignoreListOf } from "./ignoreList.ts";
import { withoutIgnored } from "./ignoreSpec.ts";
import { generateServices } from "./generateServices.ts";
import { datasourceEnginesOf, engineDatasourceOf, overlayDatasource } from "./datasourceYaml.ts";
import { sqlDialectsFromEnv } from "./sqlDialects.ts";

const place = (dir: string, entries: GenerateEntry[]): GenerateEntry[] =>
  dir === "" ? entries : entries.map((entry) => ({ ...entry, filename: `${dir}/${entry.filename}` }));

const remap = (entries: GenerateEntry[], settings: Record<string, string>, dialect: Dialect): GenerateEntry[] => {
  const casing = createCasingStrategy(dialect, settings);
  return entries.map((entry) => ({ ...entry, filename: caseDirectories(entry.filename, casing) }));
};

const context = (request: GenerateRequest): GenerateContext => ({ reader: request.reader, settings: request.settings });

const withProviderWrites = async (
  request: GenerateRequest,
  models: RepositoryModel[],
  typeOptions: Awaited<ReturnType<typeof typeOptionsOf>>,
  ignoredRepositories: Set<string>,
): Promise<RepositoryModel[]> => {
  const byProvider: Record<string, RepositoryModel[]> = {};
  for (const engine of await datasourceEnginesOf(request.reader, request.settings)) {
    const yaml = await engineDatasourceOf(request.reader, engine);
    if (yaml === undefined) continue;
    byProvider[engine] = planRepositories(
      await DeterministicParser(overlayDatasource(request.reader, yaml)).parse(request.settings),
      request.dialect,
      request.settings,
      typeOptions,
      ignoredRepositories,
    );
  }
  return Object.keys(byProvider).length === 0
    ? models
    : models.map((model) => ({
        ...model,
        optionsByProvider: Object.fromEntries(
          Object.entries(byProvider).map(([engine, planned]) => [
            engine,
            planned.find((item) => item.specName === model.specName) ?? model,
          ]),
        ),
      }));
};

const planned = async (request: GenerateRequest) => {
  const language = await languageOf(request.dialect);
  const spec = await DeterministicParser(request.reader).parse(request.settings);
  const typeOptions = await typeOptionsOf(request.reader);
  const ignore = await ignoreListOf(request.reader, spec);
  const models = planRepositories(spec, request.dialect, request.settings, typeOptions, ignore.repositories);
  return {
    language,
    spec,
    ignore,
    casing: createCasingStrategy(request.dialect, request.settings),
    models: await withProviderWrites(request, models, typeOptions, ignore.repositories),
  };
};

export const deterministic: CodeGenerationProvider = {
  name: "deterministic",
  generateTypes: async (request) => {
    const language = await languageOf(request.dialect);
    const spec = await DeterministicParser(request.reader).parse(request.settings);
    const ignore = await ignoreListOf(request.reader, spec);
    const ctx = { ...context(request), reader: withoutIgnored(request.reader, ignore.types, "types") };
    const casing = createCasingStrategy(request.dialect, request.settings);
    return remap(
      [
        ...place(language.typesPrefix(casing, "datasource"), await language.types.datasource(ctx)),
        ...place(language.typesPrefix(casing, "view"), await language.types.views(ctx)),
      ],
      request.settings,
      request.dialect,
    );
  },
  generateSchema: async (request) => {
    const { language, models, spec, ignore, casing } = await planned(request);
    const generatedSpec = {
      ...spec,
      types: spec.types.filter((type) => !ignore.types.has(type.name)),
      expandedTypes: spec.expandedTypes.filter((type) => !ignore.types.has(type.name)),
    };
    return remap(
      place(
        caseDirectories("schemas", casing),
        language.generateSchema(
          models.filter((model) => !ignore.schema.has(model.specName)),
          request.settings,
          generatedSpec,
        ),
      ),
      request.settings,
      request.dialect,
    );
  },
  generateRepositories: async (request) => {
    const { language, models, spec, ignore, casing } = await planned(request);
    const paths = new Paths();
    const generatedSpec = {
      ...spec,
      types: spec.types.filter((type) => !ignore.types.has(type.name)),
      expandedTypes: spec.expandedTypes.filter((type) => !ignore.types.has(type.name)),
    };
    return remap(
      place(
        caseDirectories(paths.repositoriesDir(), casing),
        language.generate(models, request.settings, generatedSpec),
      ),
      request.settings,
      request.dialect,
    );
  },
  generateServices: async (request) => {
    const casing = createCasingStrategy(request.dialect, request.settings);
    return remap(
      place(caseDirectories("services", casing), await generateServices(request)),
      request.settings,
      request.dialect,
    );
  },
  generateDatasource: async (request) => {
    const spec = await DeterministicParser(request.reader).parse(request.settings);
    const ignore = await ignoreListOf(request.reader, spec);
    return place(
      "sql",
      await generateSql(
        { ...context(request), reader: withoutIgnored(request.reader, ignore.datasource, "datasource") },
        sqlDialectsFromEnv(request.env ?? {}),
        request.cwd,
      ),
    );
  },
};
