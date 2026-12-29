import { isAbsolute, join } from "node:path";
import type { Flags, VersionCommand } from "../parse.ts";
import type { Deps } from "../io.ts";
import { VersionSnapshot } from "@deterministic-code/deterministic-generators-common/parser";
import type { Json } from "./delta.ts";
import { discoverModules, usesModuleVersions, type ModuleSpec } from "./modules.ts";
import { parseYaml, render } from "./render.ts";

const versionDir = /^version-\d{8}T\d{6}Z-(\d{3})$/;

const at = (root: string, path: string): string => (isAbsolute(path) ? path : join(root, path));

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
): Promise<string> => {
  const before = VersionSnapshot.combine(await diffsOf(deps, dir, versions)).documents as { [path: string]: Json };
  const current: string[] = [];
  for (const path of files) {
    try {
      await deps.fs.readFile(join(dir, path));
      current.push(path);
    } catch {
      /* missing live file is a removal */
    }
  }
  const paths = [...new Set([...Object.keys(before), ...current])].filter((path) => path !== "ignore.yaml");
  return render(
    await Promise.all(
      paths.map(async (path) => ({
        path,
        before: before[path],
        after: current.includes(path) ? parseYaml(await deps.fs.readFile(join(dir, path))) : undefined,
      })),
    ),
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

const applyModules = async (
  command: VersionCommand,
  flags: Flags,
  deps: Deps,
  now: () => Date,
  root: string,
): Promise<void> => {
  const modules = await discoverModules(deps.fs, root);
  const chained = await deps.fs.readdir(join(root, "versions")).catch(() => [] as string[]);
  const known = [...modules];
  for (const name of chained) {
    if (!known.some((module) => module.name === name)) known.push({ name, files: [], dependsOn: [] });
  }
  const selected = command.modules.length === 0 ? known : known.filter((module) => command.modules.includes(module.name));
  const unknown = command.modules.filter((name) => !known.some((module) => module.name === name));
  if (unknown.length > 0) throw new Error(`unknown module ${unknown[0]}`);
  const wrote: string[] = [];
  for (const module of selected) {
    const dir = join(root, "versions", module.name);
    const versions = listedVersions(await deps.fs.readdir(dir).catch(() => [] as string[]));
    const before = VersionSnapshot.combine(await diffsOf(deps, root, versions.map((name) => join("versions", module.name, name)))).documents;
    const yaml = await snapshot(deps, root, [...new Set([...module.files, ...Object.keys(before)])], versions.map((name) => join("versions", module.name, name)));
    if (yaml === "") {
      if (flags.dryRun) deps.log(`${module.name}: unchanged`);
      continue;
    }
    wrote.push(await writeDiff(deps, flags, dir, versions, yaml, now));
  }
  if (wrote.length === 0) {
    deps.log("unchanged");
    return;
  }
  for (const path of wrote) deps.log(path);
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
