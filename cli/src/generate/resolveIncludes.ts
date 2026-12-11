import { basename, dirname, resolve } from "node:path";
import { parse, stringify } from "yaml";
import {
  resolveIncludes as foldIncludes,
  resolveSeedIncludes as foldSeedIncludes,
} from "@deterministic-code/deterministic-generators-common/includes";
import type { Fs } from "../io.ts";

type Include = { file?: string; types?: { filter?: string } };
type Doc = { includes?: Include[] };

const asDoc = (text: string): Doc | undefined => {
  const parsed = parse(text);
  if (parsed === null || typeof parsed !== "object" || Array.isArray(parsed)) return undefined;
  return parsed as Doc;
};

const isFile = (entry: Include): entry is Include & { file: string } =>
  typeof entry.file === "string" && entry.file.length > 0;

const emptyBodies: Record<string, string> = {
  "datasource_seeds.yaml": "version: 1.0.0\nseeds: []\n",
  "services.yaml": "version: 1.0.0\nservices: []\n",
};

const emptyInclude = (path: string): string => emptyBodies[basename(path)] ?? "types: []\n";

const isMissing = (error: unknown): boolean =>
  error instanceof Error &&
  (error.message === "ENOENT" || ("code" in error && (error as { code?: unknown }).code === "ENOENT"));

type ServiceDoc = {
  version?: unknown;
  includes?: Include[];
  services?: unknown;
};

type IncludedFile = { text: string; key: string; ctx: { baseDir?: string } };

type ServiceCtx = {
  baseDir?: string;
  visited?: Set<string>;
  loaded?: Set<string>;
};

const asServiceDoc = (value: unknown): ServiceDoc =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as ServiceDoc) : {};

const serviceEntries = (doc: ServiceDoc): unknown[] => (Array.isArray(doc.services) ? doc.services : []);

const foldServiceIncludes = async (
  rootYaml: string,
  load: (include: Include, ctx: { baseDir?: string }) => Promise<IncludedFile>,
  ctx: ServiceCtx = {},
): Promise<{ yaml: string }> => {
  const doc = asServiceDoc(parse(rootYaml));
  const includes = (Array.isArray(doc.includes) ? doc.includes : []).filter(isFile);
  if (includes.length === 0) return { yaml: rootYaml };
  const visited = ctx.visited ?? new Set<string>();
  const loaded = ctx.loaded ?? new Set<string>();
  const included: unknown[] = [];
  let version = doc.version;
  for (const include of includes) {
    const child = await load(include, { baseDir: ctx.baseDir });
    if (visited.has(child.key)) throw new Error(`include cycle detected at '${child.key}'`);
    if (loaded.has(child.key)) continue;
    loaded.add(child.key);
    const folded = await foldServiceIncludes(child.text, load, {
      baseDir: child.ctx.baseDir,
      visited: new Set(visited).add(child.key),
      loaded,
    });
    const parsed = asServiceDoc(parse(folded.yaml));
    if (version === undefined && parsed.version !== undefined) version = parsed.version;
    included.push(...serviceEntries(parsed));
  }
  const extras = Object.fromEntries(
    Object.entries(doc).filter(([key]) => key !== "includes" && key !== "services" && key !== "version"),
  );
  return {
    yaml: stringify({
      ...(version === undefined ? {} : { version }),
      ...extras,
      services: [...included, ...serviceEntries(doc)],
    }),
  };
};

export const resolveIncludes = async (fs: Fs, path: string, text: string): Promise<string> => {
  const doc = asDoc(text);
  const includes = Array.isArray(doc?.includes) ? doc.includes : [];
  const files = includes.filter(isFile);
  if (doc === undefined || files.length === 0) return text;
  const body = stringify({ ...doc, includes: files });
  const baseDir = dirname(path);
  const readIncluded = async (include: { file?: string }, from: string): Promise<IncludedFile> => {
    const file = include.file ?? "";
    if (file.length === 0) return { text: emptyInclude(path), key: resolve(from, "#"), ctx: { baseDir: from } };
    const child = resolve(from, file);
    try {
      return { text: await fs.readFile(child), key: child, ctx: { baseDir: dirname(child) } };
    } catch (error) {
      if (!isMissing(error)) throw error;
      throw new Error(`cannot resolve include '${file}'`);
    }
  };
  const yaml =
    basename(path) === "services.yaml"
      ? (await foldServiceIncludes(body, (include, ctx) => readIncluded(include, ctx.baseDir!), { baseDir })).yaml
      : (
          await (basename(path) === "datasource_seeds.yaml" ? foldSeedIncludes : foldIncludes)(
            body,
            async (include, ctx) => readIncluded(include, ctx.baseDir!),
            { baseDir },
          )
        ).yaml;
  const filters = includes.filter((entry) => !isFile(entry));
  return filters.length === 0 ? yaml : stringify({ ...asDoc(yaml), includes: filters });
};
