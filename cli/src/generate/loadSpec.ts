import { join } from "node:path";
import type { Fs } from "../io.ts";
import { defaultDatasourceYaml } from "./defaultDatasourceYaml.ts";
import { settingsFrom } from "./settingsFlat.ts";
import { resolveIncludes } from "./resolveIncludes.ts";
import { discoverModules, includeFiles, moduleOrder, resolveInclude, usesModuleVersions } from "../version/modules.ts";

export { defaultDatasourceYaml };

const specFiles = [
  "types.yaml",
  "datasource.yaml",
  "datasource_seeds.yaml",
  "services.yaml",
  "routes.yaml",
  "ignore.yaml",
] as const;

const readOptional = async (fs: Fs, path: string): Promise<string | undefined> => {
  try {
    return await fs.readFile(path);
  } catch {
    return undefined;
  }
};

const versionDir = /^version-\d{8}T\d{6}Z-\d{3}$/;

const loadDiffs = async (fs: Fs, dir: string, prefix: string, names: string[], files: Record<string, string>): Promise<string[]> => {
  const versionFiles: string[] = [];
  for (const name of names.filter((entry) => versionDir.test(entry)).sort()) {
    const path = prefix === "" ? `${name}/diff.yaml` : `${prefix}/${name}/diff.yaml`;
    const text = await readOptional(fs, join(dir, path));
    if (text === undefined) continue;
    files[path] = text;
    versionFiles.push(path);
  }
  return versionFiles;
};

export const loadSpec = async (
  fs: Fs,
  dir: string,
): Promise<{ files: Record<string, string>; settings: Record<string, string> }> => {
  const files: Record<string, string> = {};
  for (const name of specFiles) {
    const text = await readOptional(fs, join(dir, name));
    if (text !== undefined) files[name] = text;
  }
  if (files["types.yaml"] === undefined) throw new Error(`missing types.yaml in ${dir}`);
  files["types.yaml.authored"] = files["types.yaml"];
  files["types.yaml"] = await resolveIncludes(fs, join(dir, "types.yaml"), files["types.yaml"]);
  const names = await fs.readdir(dir).catch(() => [] as string[]);
  for (const name of names) {
    if (!/^datasource\.[a-z0-9]+\.yaml$/.test(name)) continue;
    const text = await readOptional(fs, join(dir, name));
    if (text === undefined) continue;
    files[`${name}.authored`] = text;
    files[name] = await resolveIncludes(fs, join(dir, name), text);
  }
  files["datasource.yaml"] ??= defaultDatasourceYaml;
  files["datasource.yaml.authored"] = files["datasource.yaml"];
  files["datasource.yaml"] = await resolveIncludes(fs, join(dir, "datasource.yaml"), files["datasource.yaml"]);
  if (files["datasource_seeds.yaml"] !== undefined) {
    files["datasource_seeds.yaml.authored"] = files["datasource_seeds.yaml"];
    files["datasource_seeds.yaml"] = await resolveIncludes(
      fs,
      join(dir, "datasource_seeds.yaml"),
      files["datasource_seeds.yaml"],
    );
  }
  if (files["services.yaml"] !== undefined) {
    files["services.yaml"] = await resolveIncludes(fs, join(dir, "services.yaml"), files["services.yaml"]);
  }
  const modules = await discoverModules(fs, dir);
  for (const module of modules) {
    for (const name of module.files) {
      if (files[name] !== undefined) continue;
      const text = await readOptional(fs, join(dir, name));
      if (text !== undefined) files[name] = text;
    }
  }
  const loadNestedIncludes = async (name: string, text: string): Promise<void> => {
    for (const raw of includeFiles(text)) {
      const resolved = resolveInclude(name, raw);
      if (files[resolved] !== undefined || files[raw] !== undefined) continue;
      const nested = await readOptional(fs, join(dir, resolved));
      const child = nested ?? (await readOptional(fs, join(dir, raw)));
      if (child === undefined) continue;
      const key = nested === undefined ? raw : resolved;
      files[key] = child;
      await loadNestedIncludes(key, child);
    }
  };
  for (const [name, text] of Object.entries(files)) {
    if (name.endsWith(".yaml") && !name.endsWith(".authored")) await loadNestedIncludes(name, text);
  }
  const moduleLayout = await usesModuleVersions(fs, dir);
  const versionFiles: string[] = [];
  if (moduleLayout && names.includes("versions")) {
    for (const module of (await fs.readdir(join(dir, "versions")).catch(() => [] as string[])).sort()) {
      const listed = await fs.readdir(join(dir, "versions", module)).catch(() => [] as string[]);
      versionFiles.push(...(await loadDiffs(fs, dir, `versions/${module}`, listed, files)));
    }
  } else {
    versionFiles.push(...(await loadDiffs(fs, dir, "", names, files)));
  }
  const order = moduleOrder(modules);
  return {
    files,
    settings: {
      ...settingsFrom(await readOptional(fs, join(dir, "settings.yaml"))),
      "paths.deterministic": dir,
      "version.modules": order.join(","),
      ...Object.fromEntries(modules.map((module) => [`version.files.${module.name}`, module.files.join(",")])),
      ...Object.fromEntries(modules.map((module) => [`version.depends.${module.name}`, module.dependsOn.join(",")])),
      ...(versionFiles.length ? { "version.diffs": versionFiles.join("\n") } : {}),
      ...(moduleLayout && versionFiles.some((path) => path.startsWith("versions/")) ? { "version.layout": "modules" } : {}),
    },
  };
};
