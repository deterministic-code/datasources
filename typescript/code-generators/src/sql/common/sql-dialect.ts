import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import {
  DriverLoader,
  ProviderCatalog,
  ProviderNotInstalledError,
  type IDriver,
  type IStatement,
  type StatementNaming,
} from "@deterministic-code/datasources";

export type SqlDialect = string;

const loaded = new Map<string, IDriver>();

const named = (dialect: string): string =>
  ProviderCatalog.default[dialect] === undefined
    ? (() => {
        throw new Error(`Unknown SQL dialect "${dialect}".`);
      })()
    : dialect;

export const register = (dialect: string, driver: IDriver): void => {
  if (driver.statementRenderer == null) throw new Error(`"${dialect}" is not a SQL dialect.`);
  loaded.set(named(dialect), driver);
};

export const forgetDialects = (): void => {
  loaded.clear();
};

const packageName = (dir: string): string | undefined => {
  const pkg = join(dir, "package.json");
  if (!existsSync(pkg)) return undefined;
  return JSON.parse(readFileSync(pkg, "utf8")).name as string;
};

const generatorInstallRoot = (): string | undefined => {
  let dir = dirname(fileURLToPath(import.meta.url));
  for (;;) {
    if (packageName(dir) === "@deterministic-code/datasources-code-generators") return dir;
    const parent = dirname(dir);
    if (parent === dir) return undefined;
    dir = parent;
  }
};

const tryLoad = (catalog: ProviderCatalog, root: string): IDriver | undefined => {
  try {
    const driver = DriverLoader.load(catalog, root);
    return driver.statementRenderer == null ? undefined : driver;
  } catch {
    return undefined;
  }
};

export const dialectDriver = (dialect: string, cwd = process.cwd()): IDriver => {
  const key = named(dialect);
  const hit = loaded.get(key);
  if (hit !== undefined) return hit;
  const catalog = ProviderCatalog.default[key];
  const installed = generatorInstallRoot();
  const driver =
    (installed === undefined ? undefined : tryLoad(catalog, installed)) ?? tryLoad(catalog, cwd);
  if (driver === undefined) throw new ProviderNotInstalledError(key);
  loaded.set(key, driver);
  return driver;
};

export const requireDialect = (language: string): SqlDialect => {
  dialectDriver(language);
  return language;
};

const entryOf = (manifest: {
  main?: string;
  module?: string;
  exports?: { "."?: string | { import?: string; default?: string; require?: string } };
}): string => {
  const exp = manifest.exports?.["."];
  return typeof exp === "string"
    ? exp
    : (exp?.import ?? exp?.default ?? exp?.require ?? manifest.main ?? manifest.module ?? "index.js");
};

const consumerPackage = (location: string, cwd: string): string =>
  join(cwd, "node_modules", location, "package.json");

export const ensureDialect = async (language: string, cwd = process.cwd()): Promise<SqlDialect> => {
  const dialect = named(language);
  if (loaded.has(dialect)) return dialect;
  try {
    dialectDriver(dialect, cwd);
    return dialect;
  } catch {
    const catalog = ProviderCatalog.default[dialect];
    const pkg = consumerPackage(catalog.location, cwd);
    if (!existsSync(pkg)) throw new ProviderNotInstalledError(dialect);
    const entry = entryOf(JSON.parse(readFileSync(pkg, "utf8")) as Parameters<typeof entryOf>[0]);
    const loadedModule = (await import(pathToFileURL(join(cwd, "node_modules", catalog.location, entry)).href)) as Record<
      string,
      new () => IDriver
    >;
    const Type = loadedModule[catalog.module];
    if (typeof Type !== "function") throw new ProviderNotInstalledError(dialect);
    register(dialect, new Type());
    return dialect;
  }
};

export const schemaRenderer = (dialect: string, naming: StatementNaming) =>
  dialectDriver(dialect).statementRenderer!.withNaming(naming);

const endsWithBatchSeparator = (sql: string): boolean => {
  const last = sql.split("\n").pop()?.trim() ?? "";
  return /^GO$/i.test(last);
};

export const renderSql = (dialect: string, statement: IStatement): string => {
  const sql = dialectDriver(dialect).statementRenderer!.render(statement).trimEnd();
  return sql === "" || /[;/]$/.test(sql) || endsWithBatchSeparator(sql) ? sql : `${sql};`;
};

export const dialectsFromSettings = (
  raw: string | undefined,
): SqlDialect[] => {
  if (raw === undefined || raw === "") return ["sqlite"];
  const out: SqlDialect[] = [];
  for (const name of raw.split(",")) {
    const key = name.trim();
    if (key === "") continue;
    const dialect = requireDialect(key);
    if (!out.includes(dialect)) out.push(dialect);
  }
  return out.length > 0 ? out : ["sqlite"];
};
