import { mkdir, readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const cli = join(root, "cli");
const require = createRequire(join(cli, "package.json"));
const outfile = join(root, "docs/public/generator.js");

const quote = (text) => JSON.stringify(text);

const rustContents = async (dir) => {
  const repository = await readFile(join(dir, "repository.rs.tmpl"), "utf8");
  const crud = await readFile(join(dir, "crud.rs.tmpl"), "utf8");
  return {
    repositoryTmpl: repository.replaceAll("{{>crud}}", crud),
    registryTmpl: await readFile(join(dir, "registry.rs.tmpl"), "utf8"),
    modTmpl: await readFile(join(dir, "mod.rs.tmpl"), "utf8"),
    crateModTmpl: await readFile(join(dir, "crate_mod.rs.tmpl"), "utf8"),
    schemaObjectsTmpl: await readFile(join(dir, "schema_objects.rs.tmpl"), "utf8"),
    serviceTmpl: await readFile(join(dir, "service.rs.tmpl"), "utf8"),
  };
};

const templateLoaders = {
  csharp: async (dir) => ({
    repositoryTmpl: await readFile(join(dir, "repository.cs.tmpl"), "utf8"),
    registryTmpl: await readFile(join(dir, "registry.cs.tmpl"), "utf8"),
    serviceTmpl: await readFile(join(dir, "service.cs.tmpl"), "utf8"),
  }),
  rust: rustContents,
  typescript: async (dir) => ({
    repositoryTmpl: await readFile(join(dir, "repository.ts.tmpl"), "utf8"),
    registryTmpl: await readFile(join(dir, "registry.ts.tmpl"), "utf8"),
    serviceTmpl: await readFile(join(dir, "service.ts.tmpl"), "utf8"),
  }),
};

const exportedConsts = (values) =>
  Object.entries(values)
    .map(([name, text]) => `export const ${name} = ${quote(text)};`)
    .join("\n");

const inlineTemplates = {
  name: "inline-templates",
  setup(build) {
    build.onLoad(
      { filter: /cli[\\/]src[\\/]generate[\\/]templates[\\/](csharp|rust|typescript)\.ts$/ },
      async (args) => {
        const lang = args.path.replace(/\\/g, "/").split("/").at(-1).replace(/\.ts$/, "");
        return { contents: exportedConsts(await templateLoaders[lang](join(dirname(args.path), lang))), loader: "js" };
      },
    );
    build.onLoad({ filter: /[/\\]dist[/\\]resources[/\\][^/\\]+\.js$/ }, async (args) => {
      if (!args.path.includes("@deterministic-code")) return;
      const mod = await import(pathToFileURL(args.path).href);
      const body = Object.entries(mod)
        .filter(([name]) => name !== "default")
        .map(([name, value]) => `export const ${name} = ${JSON.stringify(value)};`)
        .join("\n");
      return { contents: body, loader: "js" };
    });
  },
};

const stubSqlRoot = {
  name: "stub-sql-root",
  setup(build) {
    build.onResolve({ filter: /^@deterministic-code\/datasources-code-generators$/ }, () => ({
      path: "datasources-code-generators-root",
      namespace: "stub-sql",
    }));
    build.onLoad({ filter: /.*/, namespace: "stub-sql" }, () => ({
      contents: "export const generateSql = async () => [];",
      loader: "js",
    }));
  },
};

let esbuild;
try {
  esbuild = require("esbuild");
} catch {
  console.error("Install CLI packages first: npm ci --prefix cli && npm run prepare --prefix cli");
  process.exit(1);
}

await mkdir(dirname(outfile), { recursive: true });
await esbuild.build({
  absWorkingDir: root,
  entryPoints: [join(root, "cli/src/generate/docsGenerate.ts")],
  bundle: true,
  format: "esm",
  platform: "browser",
  outfile,
  logLevel: "warning",
  alias: {
    "node:path": join(root, "scripts/docs-path-shim.mjs"),
    path: join(root, "scripts/docs-path-shim.mjs"),
    "node:fs": join(root, "scripts/docs-fs-shim.mjs"),
    fs: join(root, "scripts/docs-fs-shim.mjs"),
    "node:fs/promises": join(root, "scripts/docs-fs-shim.mjs"),
    "node:module": join(root, "scripts/docs-module-shim.mjs"),
    "node:util": join(root, "scripts/docs-util-shim.mjs"),
    util: join(root, "scripts/docs-util-shim.mjs"),
    "node:crypto": join(root, "scripts/docs-crypto-shim.mjs"),
    crypto: join(root, "scripts/docs-crypto-shim.mjs"),
    "node:url": join(root, "scripts/docs-url-shim.mjs"),
    url: join(root, "scripts/docs-url-shim.mjs"),
  },
  plugins: [inlineTemplates, stubSqlRoot],
});

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  console.log(outfile);
}
