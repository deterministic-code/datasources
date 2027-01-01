import { dirname, join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { parse, stringify } from "yaml";
import type { IStatement } from "@deterministic-code/datasources";
import type { SeedRow } from "@deterministic-code/deterministic-generators-common/parser";
import {
  resolveIncludes as foldIncludes,
  resolveSeedIncludes as foldSeedIncludes,
} from "@deterministic-code/deterministic-generators-common/includes";
import type { GenerateContext } from "@deterministic-code/generators-common/generate-context";
import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { DeterministicParser, VersionSnapshot } from "@deterministic-code/deterministic-generators-common/parser";
import { createCasing, type PackCasing } from "./default-casing.ts";
import { buildLiveTables, sqlTablesFrom } from "./sql-schema.ts";
import { renderSql, schemaRenderer, type SqlDialect } from "./sql-dialect.ts";
import { schemaDiff, type SchemaSnapshot } from "./schema-diff.ts";
import { addedSeeds, seedDeletes, seedSections } from "./seed-generator.ts";
import { batchSeparatorOf, joinBatches } from "./join-batches.ts";
import { byGroupsFromDatasource } from "./datasource-by-fields.ts";
import { procedureStatementsForTable } from "./generate-procedures.ts";
import { datasourceSettings, hasAuditColumns, type LiveTable } from "./sql-schema.ts";

const versionDiff = /^(?:versions\/[^/]+\/)?version-\d{8}T\d{6}Z-\d{3}\/diff\.yaml$/;

const defaultDatasourceYaml = `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type" || tag == "view_type"
types: []
`;

export const versionDiffPaths = (settings: Record<string, string>): string[] =>
  (settings["version.diffs"] ?? "")
    .split("\n")
    .map((path) => path.trim())
    .filter((path) => versionDiff.test(path));

const own = (obj: object, key: string) => Object.prototype.hasOwnProperty.call(obj, key);

type Diff = Parameters<typeof VersionSnapshot.combine>[0][number];

const parseDiff = (text: string, source: string): Diff => {
  const value = parse(text) as Diff;
  if (value == null || typeof value !== "object" || Array.isArray(value))
    throw new Error(`${source}: expected a mapping`);
  return value;
};

const posixPath = (path: string): string => path.replaceAll("\\", "/");

const resolveInclude = (fromFile: string, include: string): string => {
  const spec = posixPath(include);
  if (spec.startsWith("/")) return spec.replace(/^\/+/, "");
  const from = posixPath(fromFile);
  const base = from.includes("/") ? from.slice(0, from.lastIndexOf("/")) : "";
  const joined = base === "" ? spec : `${base}/${spec}`;
  const parts: string[] = [];
  for (const part of joined.split("/")) {
    if (part === "" || part === ".") continue;
    if (part === "..") {
      parts.pop();
      continue;
    }
    parts.push(part);
  }
  return parts.join("/");
};

const asMap = (value: unknown): Record<string, unknown> | undefined =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : undefined;

export const expandMovedDiffs = (diffs: Diff[]): Diff[] => {
  let current = VersionSnapshot.combine([]);
  return diffs.map((diff) => {
    if (diff != null && asMap(diff) === undefined) throw new Error("expected a mapping");
    const rec = asMap(diff) ?? {};
    const expanded: Record<string, unknown> = {};
    for (const [path, envelope] of Object.entries(rec)) {
      const move = asMap(envelope);
      if (move === undefined || typeof move.moved_from !== "string") {
        expanded[path] = envelope;
        continue;
      }
      const from = move.moved_from;
      const content = own(current.documents, from) ? parse(current.yaml(from)) : null;
      expanded[from] = { removed: true };
      const rest = Object.fromEntries(Object.entries(move).filter(([key]) => key !== "moved_from"));
      expanded[path] =
        Object.keys(rest).length === 0
          ? { added: true, content }
          : {
              added: true,
              content: VersionSnapshot.combine([{ [path]: { added: true, content } }, { [path]: rest }]).documents[path],
            };
    }
    current = VersionSnapshot.combine([
      Object.fromEntries(
        Object.entries(current.documents).map(([path, content]) => [path, { added: true, content }]),
      ),
      expanded as Diff,
    ]);
    return expanded as Diff;
  });
};

export const combineVersionDiffs = (diffs: Diff[]): VersionSnapshot => VersionSnapshot.combine(expandMovedDiffs(diffs));

export const skipVersionCheck = (name: string): boolean => {
  const file = posixPath(name).split("/").pop() ?? name;
  return file === "settings.yaml" || file === "services.yaml" || file === "routes.yaml" || file.endsWith("_services.yaml");
};

export const isDatasourceYaml = (name: string): boolean => (posixPath(name).split("/").pop() ?? name) === "datasource.yaml";

const fold = (path: string, text: string): string =>
  VersionSnapshot.combine([{ [path]: { added: true, content: parse(text) as Diff } }]).yaml(path);

const isKeyed = (value: unknown): value is Record<string, unknown>[] =>
  Array.isArray(value) &&
  value.length > 0 &&
  value.every((item) => item != null && typeof item === "object" && !Array.isArray(item) && Object.keys(item).length === 1);

const canonicalize = (value: unknown): unknown => {
  if (isKeyed(value)) {
    return Object.fromEntries(value.map((entry) => {
      const key = Object.keys(entry)[0]!;
      return [key, canonicalize(entry[key])];
    }));
  }
  if (Array.isArray(value)) return value.map(canonicalize);
  if (value != null && typeof value === "object") {
    return Object.fromEntries(
      Object.keys(value)
        .sort()
        .map((key) => [key, canonicalize((value as Record<string, unknown>)[key])]),
    );
  }
  return value;
};

export const snapshotMatches = (
  snapshot: VersionSnapshot,
  path: string,
  live: string | undefined,
  whenMissing: string | undefined,
): boolean => {
  const has = own(snapshot.documents, path);
  const text = live === undefined || live === "" ? whenMissing : live;
  if (text === undefined || text === "") return !has;
  const snapshotDoc = has ? snapshot.documents[path] : whenMissing === undefined ? undefined : parse(fold(path, whenMissing));
  if (snapshotDoc === undefined) return false;
  return isDeepStrictEqual(canonicalize(snapshotDoc), canonicalize(parse(text)));
};

type Include = { file?: string; types?: { filter?: string } };

const movedPaths = (diffs: Diff[]): Map<string, string> => {
  const hops = new Map<string, string>();
  for (const diff of diffs) {
    for (const [path, envelope] of Object.entries(asMap(diff) ?? {})) {
      const move = asMap(envelope);
      if (move !== undefined && typeof move.moved_from === "string") hops.set(move.moved_from, path);
    }
  }
  const resolved = new Map<string, string>();
  for (const from of hops.keys()) {
    const seen = new Set<string>();
    let cur = from;
    while (hops.has(cur) && !seen.has(cur)) {
      seen.add(cur);
      cur = hops.get(cur)!;
    }
    if (cur !== from) resolved.set(from, cur);
  }
  return resolved;
};

const expand = async (
  files: Record<string, string>,
  name: string,
  missing?: (file: string) => Promise<string | undefined>,
  moved?: Map<string, string>,
): Promise<string> => {
  const text = files[name];
  const parsed = parse(text) as { includes?: Include[] } | null;
  if (parsed == null || typeof parsed !== "object" || Array.isArray(parsed)) return text;
  const includes = Array.isArray(parsed.includes) ? parsed.includes : [];
  const fileIncludes = includes.filter((entry) => typeof entry.file === "string" && entry.file.length > 0);
  if (fileIncludes.length === 0) return text;
  const seeds = name === "datasource_seeds.yaml" || name.endsWith("/datasource_seeds.yaml");
  const fold = seeds ? foldSeedIncludes : foldIncludes;
  const empty = seeds ? "version: 1.0.0\nseeds: []\n" : "types: []\n";
  const load = async (path: string): Promise<string | undefined> =>
    files[path] ?? (missing === undefined ? undefined : await missing(path));
  const { yaml } = await fold(
    stringify({ ...parsed, includes: fileIncludes }),
    async (include, ctx) => {
      const root = ctx.baseDir ?? "";
      const file = include.file ?? "";
      if (file.length === 0) return { text: empty, key: `${root}#`, ctx: { baseDir: root } };
      const child = resolveInclude(root === "" ? name : `${posixPath(root)}/include.yaml`, file);
      const relocated = moved?.get(child) ?? moved?.get(file);
      const folder = folderLayout(child) ?? folderLayout(file);
      const included =
        (await load(child)) ??
        (await load(file)) ??
        (relocated === undefined ? undefined : await load(relocated)) ??
        (folder === undefined ? undefined : await load(folder));
      return { text: included ?? empty, key: child, ctx: { baseDir: dirname(child) } };
    },
    { baseDir: dirname(name) },
  );
  const filters = includes.filter((entry) => !(typeof entry.file === "string" && entry.file.length > 0));
  return filters.length === 0 ? yaml : stringify({ ...(parse(yaml) as object), includes: filters });
};

const filesOf = async (snapshot: VersionSnapshot): Promise<Record<string, string>> => {
  const files: Record<string, string> = {};
  for (const path of Object.keys(snapshot.documents)) files[path] = snapshot.yaml(path);
  files["datasource.yaml"] ??= defaultDatasourceYaml;
  if (files["types.yaml"] !== undefined) files["types.yaml"] = await expand(files, "types.yaml");
  files["datasource.yaml"] = await expand(files, "datasource.yaml");
  if (files["datasource_seeds.yaml"] !== undefined) {
    files["datasource_seeds.yaml"] = await expand(files, "datasource_seeds.yaml");
  }
  return files;
};

const compile = async (
  snapshot: VersionSnapshot,
  settings: Record<string, string>,
): Promise<SchemaSnapshot & { seeds: Map<string, SeedRow[]> }> => {
  const spec = await DeterministicParser(memoryReader(await filesOf(snapshot))).parse(settings);
  const types = sqlTablesFrom(spec);
  const naming = createCasing(settings).naming;
  return { tables: buildLiveTables(types, naming), naming, seeds: spec.datasourceSeeds };
};

const emptySnapshot = (settings: Record<string, string>): Promise<SchemaSnapshot & { seeds: Map<string, SeedRow[]> }> =>
  compile(VersionSnapshot.combine([]), settings);

const pad = (n: number): string => String(n).padStart(4, "0");

const renderAll = (dialect: SqlDialect, statements: IStatement[], separator: string): string =>
  joinBatches(
    statements.map((statement) => renderSql(dialect, statement)),
    separator,
  );

/** Replay frozen diffs, fail when live types/datasource YAML drifted, emit per-version SQL. */
export const versionMigrationFiles = async (
  dialect: SqlDialect,
  ctx: GenerateContext,
  casing: PackCasing,
  live: { typesYaml: string | undefined; datasourceYaml: string | undefined },
): Promise<{ files: { path: string; content: string }[]; count: number }> => {
  const paths = versionDiffPaths(ctx.settings);
  if (paths.length === 0) return { files: [], count: 0 };
  if (ctx.settings["version.layout"] === "modules") return moduleMigrationFiles(dialect, ctx, casing);

  const diffs: Diff[] = [];
  const snapshots: VersionSnapshot[] = [];
  for (const path of paths) {
    const text = await ctx.reader.read(path);
    if (text === "") continue;
    diffs.push(parseDiff(text, path));
    snapshots.push(VersionSnapshot.combine(diffs));
  }
  if (snapshots.length === 0) return { files: [], count: 0 };

  const last = snapshots[snapshots.length - 1]!;
  const covered = async (name: string) => (await ctx.reader.exists(name)) && (await ctx.reader.read(name)) !== "";
  const engine = `datasource.${dialect}.yaml`;
  if (!snapshotMatches(last, "types.yaml", live.typesYaml, undefined)) {
    throw new Error("types.yaml or datasource.yaml differs from the frozen version diffs; run datasources version first");
  }
  if (!(await covered(engine))) {
    if (!(await covered("datasource.yaml"))) {
      throw new Error(`${dialect} requires datasource.${dialect}.yaml or datasource.yaml`);
    }
    if (!snapshotMatches(last, "datasource.yaml", live.datasourceYaml, defaultDatasourceYaml)) {
      throw new Error("types.yaml or datasource.yaml differs from the frozen version diffs; run datasources version first");
    }
  }

  const files: { path: string; content: string }[] = [];
  let previous = await emptySnapshot(ctx.settings);
  let number = 0;
  for (const snapshot of snapshots) {
    const current = await compile(snapshot, ctx.settings);
    const up = [
      ...schemaDiff(dialect, previous, current, ctx.settings),
      ...procedureDiff(dialect, ctx.settings, previous, current),
    ];
    const down = [
      ...schemaDiff(dialect, current, previous, ctx.settings),
      ...procedureDiff(dialect, ctx.settings, current, previous),
    ];
    const added = addedSeeds(previous.seeds, current.seeds);
    const removed = addedSeeds(current.seeds, previous.seeds);
    const seedUp = seedSections(dialect, current.tables, added, current.naming);
    const seedDown = [
      ...seedDeletes(dialect, previous.tables, added, previous.naming),
      ...seedSections(dialect, previous.tables, removed, previous.naming),
    ];
    if (up.length === 0 && down.length === 0 && seedUp.length === 0 && seedDown.length === 0) {
      previous = current;
      continue;
    }
    number += 1;
    const separator = batchSeparatorOf(ctx.settings);
    const upSql = [
      `-- Generated migration for ${dialect}`,
      renderAll(dialect, up, separator),
      ...(seedUp.length ? ["-- Seed data", joinBatches(seedUp, separator)] : []),
    ]
      .filter((line) => line !== "")
      .join("\n");
    const downSql = [
      `-- Rollback migration for ${dialect}`,
      renderAll(dialect, down, separator),
      ...(seedDown.length ? ["-- Seed data", joinBatches(seedDown, separator)] : []),
    ]
      .filter((line) => line !== "")
      .join("\n");
    files.push({
      path: `${pad(number)}_up.sql`,
      content: finalize(upSql, casing, dialect),
    });
    files.push({
      path: `${pad(number)}_down.sql`,
      content: finalize(downSql, casing, dialect),
    });
    previous = current;
  }
  return { files, count: number };
};

const fieldsOf = (table: LiveTable): string =>
  JSON.stringify(table.fields.map((field) => [field.name, field.type, field.size ?? null]));

const procedureDiff = (
  dialect: SqlDialect,
  settings: Record<string, string>,
  before: SchemaSnapshot,
  after: SchemaSnapshot,
): IStatement[] => {
  if (!datasourceSettings(settings).useStoredProcedures) return [];
  const casing = createCasing(settings);
  const previous = new Map(before.tables.map((table) => [table.name, table]));
  const groups = byGroupsFromDatasource(after.tables);
  return after.tables.flatMap((table) => {
    const prior = previous.get(table.name);
    if (prior === undefined || !hasAuditColumns(table) || fieldsOf(prior) === fieldsOf(table)) return [];
    return procedureStatementsForTable(dialect, table, casing, groups.get(table.name) ?? []);
  });
};

const finalize = (text: string, casing: PackCasing, dialect: SqlDialect): string => {
  const out = schemaRenderer(dialect, casing.naming).applyKeywords(text.replace(/\n{3,}/g, "\n\n"));
  return out.endsWith("\n") ? out : `${out}\n`;
};

const moduleDiff = /^versions\/([^/]+)\/(version-\d{8}T\d{6}Z-(\d{3}))\/diff\.yaml$/;

const splitList = (value: string | undefined): string[] =>
  (value ?? "")
    .split(",")
    .map((item) => item.trim())
    .filter((item) => item.length > 0);

const transitiveDepends = (settings: Record<string, string>, module: string, order: string[]): string[] => {
  const needed = new Set<string>();
  const walk = (name: string): void => {
    for (const dep of splitList(settings[`version.depends.${name}`])) {
      if (needed.has(dep)) continue;
      needed.add(dep);
      walk(dep);
    }
  };
  walk(module);
  return order.filter((name) => needed.has(name));
};

const typesOf = (text: string | undefined): unknown[] => {
  if (text === undefined || text === "") return [];
  const doc = parse(text) as { types?: unknown };
  return Array.isArray(doc?.types) ? doc.types : [];
};

const seedsOf = (text: string | undefined): unknown[] => {
  if (text === undefined || text === "") return [];
  const doc = parse(text) as { seeds?: unknown };
  return Array.isArray(doc?.seeds) ? doc.seeds : [];
};

const typeNames = (text: string | undefined): Set<string> =>
  new Set(
    typesOf(text).flatMap((entry) =>
      entry !== null && typeof entry === "object" && !Array.isArray(entry) ? [Object.keys(entry)[0]!] : [],
    ),
  );

export const mappedName = (module: string, file: string): string => {
  const path = posixPath(file);
  if (module === "root") return path;
  if (path === `${module}.yaml` || path === `${module}/types.yaml`) return "types.yaml";
  if (path === `${module}_datasource.yaml` || path === `${module}/datasource.yaml`) return "datasource.yaml";
  if (path === `${module}_datasource_seeds.yaml` || path === `${module}/datasource_seeds.yaml`) return "datasource_seeds.yaml";
  if (path === `${module}_services.yaml` || path === `${module}/services.yaml`) return "services.yaml";
  if (path === `${module}_routes.yaml` || path === `${module}/routes.yaml`) return "routes.yaml";
  const flatEngine = path.match(new RegExp(`^${module}_(datasource\\.[a-z0-9]+\\.yaml)$`));
  if (flatEngine?.[1] !== undefined) return flatEngine[1];
  const folderEngine = path.match(new RegExp(`^${module}/(datasource\\.[a-z0-9]+\\.yaml)$`));
  return folderEngine?.[1] ?? path;
};

const rootYaml = new Set([
  "types.yaml",
  "datasource.yaml",
  "datasource_seeds.yaml",
  "services.yaml",
  "settings.yaml",
  "routes.yaml",
  "ignore.yaml",
]);

export const folderLayout = (file: string): string | undefined => {
  const path = posixPath(file);
  if (path.includes("/")) return undefined;
  const engine = path.match(/^([^/]+)_(datasource\.[a-z0-9]+\.yaml)$/);
  if (engine !== null) return `${engine[1]}/${engine[2]}`;
  if (path.endsWith("_datasource.yaml")) return `${path.slice(0, -"_datasource.yaml".length)}/datasource.yaml`;
  if (path.endsWith("_datasource_seeds.yaml")) return `${path.slice(0, -"_datasource_seeds.yaml".length)}/datasource_seeds.yaml`;
  if (path.endsWith("_services.yaml")) return `${path.slice(0, -"_services.yaml".length)}/services.yaml`;
  if (path.endsWith("_routes.yaml")) return `${path.slice(0, -"_routes.yaml".length)}/routes.yaml`;
  if (path.endsWith(".yaml") && !rootYaml.has(path)) return `${path.slice(0, -".yaml".length)}/types.yaml`;
  return undefined;
};

const snapshotFiles = (snapshot: VersionSnapshot, module: string, files: string[]): Record<string, string> => {
  const out: Record<string, string> = {};
  const assign = (file: string): void => {
    if (!own(snapshot.documents, file)) return;
    const yaml = snapshot.yaml(file);
    out[file] = yaml;
    out[mappedName(module, file)] = yaml;
  };
  for (const file of Object.keys(snapshot.documents)) assign(file);
  for (const file of files) assign(file);
  return out;
};

const mergeSpec = async (
  parts: { mapped: Record<string, string>; nested: boolean }[],
  seeds: Record<string, string> | undefined,
  originals: Record<string, string>,
  missing?: (file: string) => Promise<string | undefined>,
  moved?: Map<string, string>,
): Promise<Record<string, string>> => {
  const types: unknown[] = [];
  const datasource: unknown[] = [];
  const mergeTypes = async (files: Record<string, string>, name: string): Promise<unknown[]> => {
    const raw = files[name] === undefined ? [] : typesOf(files[name]);
    const folded = files[name] === undefined ? [] : typesOf(await expand(files, name, missing, moved));
    const byName = new Map<string, unknown>();
    for (const entry of [...folded, ...raw]) {
      if (entry !== null && typeof entry === "object" && !Array.isArray(entry)) {
        const key = Object.keys(entry)[0];
        if (key !== undefined) byName.set(key, entry);
      }
    }
    return [...byName.values()];
  };
  for (const part of parts) {
    const files = { ...(part.nested ? originals : {}), ...part.mapped };
    if (part.mapped["types.yaml"] !== undefined) types.push(...(await mergeTypes(files, "types.yaml")));
    if (part.mapped["datasource.yaml"] !== undefined) datasource.push(...(await mergeTypes(files, "datasource.yaml")));
  }
  return {
    "types.yaml": stringify({ version: "1.0.0", types }),
    "datasource.yaml": stringify({
      version: "1.0.0",
      includes: [{ types: { filter: 'tag == "datasource_type" || tag == "view_type"' } }],
      types: datasource,
    }),
    ...(seeds?.["datasource_seeds.yaml"] === undefined
      ? {}
      : { "datasource_seeds.yaml": stringify({ version: "1.0.0", seeds: seedsOf(seeds["datasource_seeds.yaml"]) }) }),
  };
};

const compileFiles = async (
  files: Record<string, string>,
  settings: Record<string, string>,
): Promise<SchemaSnapshot & { seeds: Map<string, SeedRow[]> }> => {
  const spec = await DeterministicParser(memoryReader(await filesOf(VersionSnapshot.combine([{
    ...Object.fromEntries(Object.entries(files).map(([path, text]) => [path, { added: true, content: parse(text) }])),
  }])))).parse(settings);
  const types = sqlTablesFrom(spec);
  const naming = createCasing(settings).naming;
  return { tables: buildLiveTables(types, naming), naming, seeds: spec.datasourceSeeds };
};

const existingUps = (settings: Record<string, string>, dialect: string): string[] =>
  (settings[`migrations.existing.${dialect}`] ?? settings["migrations.existing"] ?? "")
    .split("\n")
    .map((name) => name.trim())
    .filter((name) => name.endsWith("_up.sql") && !name.includes("_custom_"))
    .sort();

const nextNumber = (names: string[]): number =>
  names.reduce((max, name) => Math.max(max, Number(name.slice(0, 4)) || 0), 0) + 1;

const moduleMigrationFiles = async (
  dialect: SqlDialect,
  ctx: GenerateContext,
  casing: PackCasing,
): Promise<{ files: { path: string; content: string }[]; count: number }> => {
  const modules = splitList(ctx.settings["version.modules"]);
  if (modules.length === 0) throw new Error("version.modules is empty");
  const paths = versionDiffPaths(ctx.settings);
  const chains = new Map<string, { seq: number; snapshot: VersionSnapshot }[]>();
  for (const module of modules) chains.set(module, []);
  const grouped = new Map<string, Diff[]>();
  const allDiffs: Diff[] = [];
  for (const path of paths) {
    const match = path.match(moduleDiff);
    if (match === null) continue;
    const module = match[1]!;
    const text = await ctx.reader.read(path);
    if (text === "") continue;
    const diffs = grouped.get(module) ?? [];
    const parsed = parseDiff(text, path);
    diffs.push(parsed);
    allDiffs.push(parsed);
    grouped.set(module, diffs);
    const list = chains.get(module) ?? [];
    list.push({ seq: Number(match[3]), snapshot: combineVersionDiffs(diffs) });
    chains.set(module, list);
  }
  const moved = movedPaths(allDiffs);

  for (const module of modules) {
    const last = chains.get(module)?.at(-1)?.snapshot;
    const files = splitList(ctx.settings[`version.files.${module}`]);
    if (last === undefined) continue;
    for (const file of files.filter((name) => !skipVersionCheck(name))) {
      const live = (await ctx.reader.exists(file)) ? await ctx.reader.read(file) : undefined;
      const authored = (await ctx.reader.exists(`${file}.authored`)) ? await ctx.reader.read(`${file}.authored`) : live;
      if (!snapshotMatches(last, file, authored, isDatasourceYaml(file) ? defaultDatasourceYaml : undefined)) {
        throw new Error(`${file} differs from the frozen version diffs; run datasources version first`);
      }
    }
  }

  const finals = new Map<string, Record<string, string>>();
  for (const module of modules) {
    const last = chains.get(module)?.at(-1)?.snapshot;
    finals.set(module, last === undefined ? {} : snapshotFiles(last, module, splitList(ctx.settings[`version.files.${module}`])));
  }

  const ownedFiles = new Set(modules.flatMap((module) => splitList(ctx.settings[`version.files.${module}`])));
  const originals: Record<string, string> = {};
  for (const module of modules) {
    const last = chains.get(module)?.at(-1)?.snapshot;
    if (last === undefined) continue;
    for (const file of splitList(ctx.settings[`version.files.${module}`])) {
      if (own(last.documents, file)) originals[file] = last.yaml(file);
    }
  }
  const missing = async (file: string): Promise<string | undefined> => {
    if (ownedFiles.has(file)) return undefined;
    return (await ctx.reader.exists(file)) ? ctx.reader.read(file) : undefined;
  };
  const partOf = (name: string, mapped: Record<string, string>): { mapped: Record<string, string>; nested: boolean } => ({
    mapped,
    nested: name !== "root",
  });
  const emitted: { module: string; seq: number; up: string; down: string }[] = [];
  for (const module of modules) {
    const deps = transitiveDepends(ctx.settings, module, modules);
    const files = splitList(ctx.settings[`version.files.${module}`]);
    let previousCompiled = await compileFiles(
      await mergeSpec(
        deps.map((dep) => partOf(dep, finals.get(dep) ?? {})),
        undefined,
        originals,
        missing,
        moved,
      ),
      ctx.settings,
    );
    let first = true;
    for (const step of chains.get(module) ?? []) {
      const currentFiles = snapshotFiles(step.snapshot, module, files);
      const owned = typeNames(currentFiles["types.yaml"]);
      const depParts = deps.map((dep) => partOf(dep, finals.get(dep) ?? {}));
      const compiled = await compileFiles(
        await mergeSpec([...depParts, partOf(module, currentFiles)], currentFiles, originals, missing, moved),
        ctx.settings,
      );
      const current = { ...compiled, seeds: new Map([...compiled.seeds].filter(([name]) => owned.has(name))) };
      const previousBase = first
        ? await compileFiles(await mergeSpec(depParts, undefined, originals, missing, moved), ctx.settings)
        : previousCompiled;
      const previous = { ...previousBase, seeds: new Map([...previousBase.seeds].filter(([name]) => owned.has(name))) };
      const up = [
        ...schemaDiff(dialect, previous, current, ctx.settings),
        ...procedureDiff(dialect, ctx.settings, previous, current),
      ];
      const down = [
        ...schemaDiff(dialect, current, previous, ctx.settings),
        ...procedureDiff(dialect, ctx.settings, current, previous),
      ];
      const added = addedSeeds(previous.seeds, current.seeds);
      const removed = addedSeeds(current.seeds, previous.seeds);
      const seedUp = seedSections(dialect, current.tables, added, current.naming);
      const seedDown = [
        ...seedDeletes(dialect, previous.tables, added, previous.naming),
        ...seedSections(dialect, previous.tables, removed, previous.naming),
      ];
      first = false;
      previousCompiled = compiled;
      if (up.length === 0 && down.length === 0 && seedUp.length === 0 && seedDown.length === 0) continue;
      const separator = batchSeparatorOf(ctx.settings);
      const upSql = [
        `-- Generated migration for ${dialect}`,
        renderAll(dialect, up, separator),
        ...(seedUp.length ? ["-- Seed data", joinBatches(seedUp, separator)] : []),
      ]
        .filter((line) => line !== "")
        .join("\n");
      const downSql = [
        `-- Rollback migration for ${dialect}`,
        renderAll(dialect, down, separator),
        ...(seedDown.length ? ["-- Seed data", joinBatches(seedDown, separator)] : []),
      ]
        .filter((line) => line !== "")
        .join("\n");
      emitted.push({
        module,
        seq: step.seq,
        up: finalize(upSql, casing, dialect),
        down: finalize(downSql, casing, dialect),
      });
    }
  }

  const existing = existingUps(ctx.settings, dialect);
  const claimed = new Set<string>();
  const moduleUp = /^(\d{4})_(.+)_(initial|\d{4})_up\.sql$/;
  const legacyUp = /^\d{4}_up\.sql$/;
  const combinedInitial = existing.find((name) => name === "0001_initial_up.sql" || name === "0001_up.sql");
  const files: { path: string; content: string }[] = [];
  let number = nextNumber(existing);
  for (const item of emitted) {
    if (item.seq === 1 && combinedInitial !== undefined) continue;
    const label = item.seq === 1 ? "initial" : pad(item.seq);
    const named = existing.find((name) => {
      if (claimed.has(name)) return false;
      const match = name.match(moduleUp);
      return match !== null && match[2] === item.module && match[3] === label;
    });
    const keep =
      named ??
      existing.find((name) => !claimed.has(name) && legacyUp.test(name));
    if (keep !== undefined) claimed.add(keep);
    const upName = keep ?? `${pad(number++)}_${item.module}_${label}_up.sql`;
    const downName = upName.replace(/_up\.sql$/, "_down.sql");
    files.push({ path: upName, content: item.up });
    files.push({ path: downName, content: item.down });
  }
  return { files, count: emitted.length };
};
