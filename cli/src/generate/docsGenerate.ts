import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import type { GenerateEntry } from "@deterministic-code/generators-common/generate-entry";
import { defaultDatasourceYaml } from "./defaultDatasourceYaml.ts";
import { deterministic } from "./DeterministicProvider.ts";
import type { Dialect } from "./GenerateRequest.ts";
import { settingsFrom } from "./settingsFlat.ts";

export type DocsGenerateTarget = "types" | "repositories" | "services";

export type DocsGenerateFile = { filename: string; contents: string };

const contentsOf = (entry: GenerateEntry): string =>
  entry.kind === "content" ? entry.contents : entry.content;

export const generateFromFiles = async (
  files: Record<string, string>,
  dialect: Dialect,
  target: DocsGenerateTarget,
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
  const request = { dialect, reader, settings: settingsFrom(undefined) };
  const entries = await {
    types: () => deterministic.generateTypes(request),
    repositories: () => deterministic.generateRepositories(request),
    services: () => deterministic.generateServices(request),
  }[target]();
  return entries.map((entry) => ({ filename: entry.filename, contents: contentsOf(entry) }));
};
