import { basename, dirname, isAbsolute, join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import {
  combineVersionDiffs,
  isDatasourceYaml,
  mappedName,
  skipVersionCheck,
  snapshotMatches,
} from "@deterministic-code/datasources-code-generators/sql/common/version-migrations";
import { defaultDatasourceYaml } from "../generate/defaultDatasourceYaml.ts";
import type { Flags, VersionCommand } from "../parse.ts";
import type { Deps } from "../io.ts";
import type { Json } from "./delta.ts";
import { discoverModules, moduleOrder, usesModuleVersions, type ModuleSpec } from "./modules.ts";
import { parseYaml, render } from "./render.ts";

const versionDir = /^version-\d{8}T\d{6}Z-(\d{3})$/;

const at = (root: string, path: string): string => (isAbsolute(path) ? path : join(root, path));

const skipCheck = skipVersionCheck;

const diffsOf = async (deps: Deps, dir: string, versions: string[]): Promise<Json[]> =>
  (
    await Promise.all(
      versions.map(async (name) => {
        const listed = await deps.fs.readdir(join(dir, name));
        if (!listed.includes("diff.yaml")) return undefined;
        const text = await deps.fs.readFile(join(dir, name, "diff.yaml"));
        return text === "" ? undefined : parseYaml(text);
      }),
    )
  ).filter((diff) => diff !== undefined);

const snapshot = async (
  deps: Deps,
  dir: string,
  files: string[],
  versions: string[],
  module = "root",
): Promise<string> => {
  const before = combineVersionDiffs(await diffsOf(deps, dir, versions)).documents as { [path: string]: Json };
  const current: string[] = [];
  const live: { [path: string]: Json } = {};
  for (const path of files) {
    try {
      live[path] = parseYaml(await deps.fs.readFile(join(dir, path)));
      current.push(path);
    } catch {
      /* missing live file is a removal */
    }
  }
  const gone = Object.keys(before).filter((path) => !current.includes(path) && path !== "ignore.yaml");
  const born = current.filter((path) => before[path] === undefined);
  const withoutIncludes = (value: Json): Json => {
    const { includes: _includes, ...rest } = value as { [key: string]: Json };
    return rest;
  };
  const sameIgnoringIncludes = (left: Json, right: Json): boolean =>
    isDeepStrictEqual(withoutIncludes(left), withoutIncludes(right));
  const movedFrom = new Map<string, string>();
  for (const path of gone) {
    const role = mappedName(module, path);
    const match =
      born.find((next) => !movedFrom.has(next) && mappedName(module, next) === role) ??
      born.find((next) => !movedFrom.has(next) && sameIgnoringIncludes(before[path]!, live[next]!));
    if (match !== undefined) movedFrom.set(match, path);
  }
  const moved = new Set(movedFrom.values());
  const paths = [...new Set([...Object.keys(before), ...current])].filter((path) => path !== "ignore.yaml" && !moved.has(path));
  return render(
    paths.map((path) => ({
      path,
      before: movedFrom.has(path) ? before[movedFrom.get(path)!] : before[path],
      after: current.includes(path) ? live[path] : undefined,
      ...(movedFrom.has(path) ? { movedFrom: movedFrom.get(path)! } : {}),
    })),
  );
};

const nextSeq = (versions: string[]): number => {
  const next =
    versions.reduce((max, name) => Math.max(max, Number(name.match(versionDir)![1])), 0) + 1;
  return next <= 999 ? next : (() => { throw new Error("version sequence exceeds 999"); })();
};

const pad = (n: number): string => String(n).padStart(3, "0");

const stamp = (date: Date): string =>
  date.toISOString().replace(/[-:]/g, "").replace(/\.\d{3}/, "");

const writeDiff = async (
  deps: Deps,
  flags: Flags,
  dir: string,
  versions: string[],
  yaml: string,
  now: () => Date,
): Promise<string> => {
  const out = join(dir, `version-${stamp(now())}-${pad(nextSeq(versions))}`, "diff.yaml");
  if (!flags.dryRun) await deps.fs.writeFile(out, yaml);
  return out;
};

const listedVersions = (names: string[]): string[] => names.filter((name) => versionDir.test(name)).sort();

const applyLegacy = async (flags: Flags, deps: Deps, now: () => Date, root: string): Promise<void> => {
  const names = await deps.fs.readdir(root);
  const versions = listedVersions(names);
  const current = names.filter((name) => name.endsWith(".yaml") && name !== "ignore.yaml").sort();
  const yaml = await snapshot(deps, root, current, versions);
  if (yaml === "") {
    deps.log("unchanged");
    return;
  }
  deps.log(await writeDiff(deps, flags, root, versions, yaml, now));
};

const dependentsOf = (name: string, modules: ModuleSpec[]): string[] => {
  const seen = new Set<string>();
  const walk = (current: string): void => {
    for (const module of modules) {
      if (!module.dependsOn.includes(current) || seen.has(module.name)) continue;
      seen.add(module.name);
      walk(module.name);
    }
  };
  walk(name);
  return [...seen];
};

const selectedModules = (command: VersionCommand, known: ModuleSpec[], discovered: ModuleSpec[]): ModuleSpec[] => {
  const unknown = command.modules.filter((name) => !known.some((module) => module.name === name));
  if (unknown.length > 0) throw new Error(`unknown module ${unknown[0]}`);
  const order = moduleOrder(discovered);
  const byName = new Map(known.map((module) => [module.name, module]));
  const orphans = known.filter((module) => !discovered.some((item) => item.name === module.name));
  if (command.modules.length === 0) return [...order.map((name) => byName.get(name)!), ...orphans];
  const extra = new Set(command.modules.flatMap((name) => dependentsOf(name, discovered)));
  for (const name of command.modules) extra.delete(name);
  return [...command.modules, ...order.filter((name) => extra.has(name))].map((name) => byName.get(name)!);
};

const liveYaml = async (deps: Deps, root: string, file: string): Promise<string | undefined> => {
  try {
    return await deps.fs.readFile(join(root, file));
  } catch {
    return undefined;
  }
};

const leftoverOf = async (
  deps: Deps,
  root: string,
  module: ModuleSpec,
  versions: string[],
): Promise<string[]> => {
  const last = combineVersionDiffs(
    await diffsOf(
      deps,
      root,
      versions.map((name) => join("versions", module.name, name)),
    ),
  );
  const leftover: string[] = [];
  for (const file of module.files.filter((name) => !skipCheck(name))) {
    if (
      snapshotMatches(
        last,
        file,
        await liveYaml(deps, root, file),
        isDatasourceYaml(file) ? defaultDatasourceYaml : undefined,
      )
    ) {
      continue;
    }
    leftover.push(`${file} differs from the frozen version diffs (${module.name})`);
  }
  return leftover;
};

const applyModules = async (
  command: VersionCommand,
  flags: Flags,
  deps: Deps,
  now: () => Date,
  root: string,
): Promise<void> => {
  const discovered = await discoverModules(deps.fs, root);
  const chained = await deps.fs.readdir(join(root, "versions")).catch(() => [] as string[]);
  const known = [...discovered];
  for (const name of chained) {
    if (!known.some((module) => module.name === name)) known.push({ name, files: [], dependsOn: [] });
  }
  const selected = selectedModules(command, known, discovered);
  const wrote: string[] = [];
  const leftover: string[] = [];
  for (const module of selected) {
    const dir = join(root, "versions", module.name);
    let versions = listedVersions(await deps.fs.readdir(dir).catch(() => [] as string[]));
    const before = combineVersionDiffs(
      await diffsOf(
        deps,
        root,
        versions.map((name) => join("versions", module.name, name)),
      ),
    ).documents;
    const yaml = await snapshot(
      deps,
      root,
      [...new Set([...module.files, ...Object.keys(before)])],
      versions.map((name) => join("versions", module.name, name)),
      module.name,
    );
    if (yaml === "") {
      if (flags.dryRun) deps.log(`${module.name}: unchanged`);
    } else {
      wrote.push(await writeDiff(deps, flags, dir, versions, yaml, now));
      versions = listedVersions([...versions, basename(dirname(wrote[wrote.length - 1]!))]);
    }
    if (!flags.dryRun) leftover.push(...(await leftoverOf(deps, root, module, versions)));
  }
  if (wrote.length === 0 && leftover.length === 0) {
    deps.log("unchanged");
    return;
  }
  for (const path of wrote) deps.log(path);
  for (const line of leftover) deps.log(line);
};

export const applyVersion = async (
  command: VersionCommand,
  flags: Flags,
  deps: Deps,
  now = () => new Date(),
): Promise<void> => {
  const root = at(flags.cwd, command.input);
  if (await usesModuleVersions(deps.fs, root)) await applyModules(command, flags, deps, now, root);
  else await applyLegacy(flags, deps, now, root);
};
