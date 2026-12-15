import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { writePerfData } from "./perf-data.mjs";

const root = dirname(fileURLToPath(new URL(".", import.meta.url)));
const artifacts = join(root, "scripts/artifacts/perf");
const composeFile = join(root, "scripts/perf.compose.yml");
const project = "datasources-perf";
const list = (name, fallback) =>
  (process.env[name] ?? fallback).split(",").map((part) => part.trim()).filter(Boolean);
const languages = list("PERF_LANGUAGES", "typescript,rust,csharp");
const providers = list("PERF_PROVIDERS", "sqlite,mysql,postgres");
const samples = list("PERF_SAMPLES", "user-roles-simple-cli,contacts-crud-enriched-medium-rest");
const rows = Number(process.env.PERF_ROWS ?? 1000);
const chunk = Number(process.env.PERF_CHUNK ?? 500);
const related = Number(process.env.PERF_RELATED ?? 10);
const strategies = list("PERF_STRATEGIES", "single,batch,procedure");

const mysqlUrl = () => process.env.MYSQL_URL || "mysql://ds:ds@127.0.0.1:23306/datasources";
const postgresUrl = () => process.env.POSTGRES_URL || "postgres://ds:ds@127.0.0.1:25432/datasources";

const compose = (...args) =>
  spawnSync("docker", ["compose", "-p", project, "-f", composeFile, ...args], {
    cwd: root,
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
  });

const leftover = () => {
  const listed = spawnSync("docker", ["ps", "-aq", "--filter", `name=${project}`], { encoding: "utf8" });
  const ids = (listed.stdout || "").trim().split(/\s+/).filter(Boolean);
  if (ids.length) spawnSync("docker", ["rm", "-f", ...ids], { encoding: "utf8" });
  const volumes = spawnSync("docker", ["volume", "ls", "-q", "--filter", `name=${project}`], { encoding: "utf8" });
  const names = (volumes.stdout || "").trim().split(/\s+/).filter(Boolean);
  if (names.length) spawnSync("docker", ["volume", "rm", "-f", ...names], { encoding: "utf8" });
};

const down = () => {
  compose("down", "-v", "--remove-orphans");
  leftover();
};

const reading = process.argv.includes("--reads");
const contactsSample = "contacts-crud-enriched-medium-rest";
const keepStore = (sample, strategy) => sample === contactsSample && strategy === "batch";
const storesPath = join(artifacts, "stores.json");

const stop = (code = 0) => {
  if (!reading) down();
  process.exit(code);
};

process.on("SIGINT", () => stop(130));
process.on("SIGTERM", () => stop(143));

const running = (service) =>
  compose("ps", "-q", "--status", "running", service).stdout.trim().length > 0;

const up = (service, recreate = true) => {
  if (!recreate && !running(service))
    throw new Error(`${service} is not running; keep npm run test:perf up (tmpfs does not survive a stop)`);
  const args = recreate
    ? ["up", "-d", "--force-recreate", "--renew-anon-volumes", "--wait", service]
    : ["up", "-d", "--wait", service];
  const result = compose(...args);
  if ((result.status ?? 1) !== 0) throw new Error(`compose up ${service}: ${result.stderr || result.stdout}`);
  if (service === "mysql" && recreate)
    compose("exec", "-T", "mysql", "mysql", "-uroot", "-proot", "-e", "GRANT ALL PRIVILEGES ON *.* TO 'ds'@'%'; FLUSH PRIVILEGES;");
};

const isolate = (provider, persist, id) => {
  if (provider === "sqlite") {
    if (persist) {
      const dir = join(artifacts, "stores");
      mkdirSync(dir, { recursive: true });
      const file = join(dir, `${id}.db`);
      rmSync(file, { force: true });
      return { url: `sqlite:///${file}`, drop: () => {} };
    }
    const dir = mkdtempSync(join(tmpdir(), "ds-perf-"));
    return { url: `sqlite:///${join(dir, "perf.db")}`, drop: () => rmSync(dir, { recursive: true, force: true }) };
  }
  const name = persist ? `ds_${id.replaceAll(/[^a-z0-9]/gi, "").slice(0, 32)}` : `ds_${crypto.randomUUID().replaceAll("-", "").slice(0, 16)}`;
  if (provider === "mysql") {
    compose("exec", "-T", "mysql", "mysql", "-uds", "-pds", "-e", `CREATE DATABASE \`${name}\``);
    const url = new URL(mysqlUrl());
    url.pathname = `/${name}`;
    return {
      url: url.toString(),
      drop: persist
        ? () => {}
        : () => compose("exec", "-T", "mysql", "mysql", "-uds", "-pds", "-e", `DROP DATABASE IF EXISTS \`${name}\``),
    };
  }
  compose("exec", "-T", "postgres", "psql", "-U", "ds", "-d", "datasources", "-c", `CREATE DATABASE ${name}`);
  compose(
    "exec",
    "-T",
    "postgres",
    "psql",
    "-U",
    "ds",
    "-d",
    name,
    "-c",
    `CREATE SCHEMA ${name}; ALTER DATABASE ${name} SET search_path TO ${name}`,
  );
  const url = new URL(postgresUrl());
  url.pathname = `/${name}`;
  url.searchParams.set("schema", name);
  return {
    url: url.href,
    drop: persist
      ? () => {}
      : () =>
          compose(
            "exec",
            "-T",
            "postgres",
            "psql",
            "-U",
            "ds",
            "-d",
            "datasources",
            "-c",
            `DROP DATABASE IF EXISTS ${name} WITH (FORCE)`,
          ),
  };
};

const rustCwd = (sample) => join(root, "samples/rust", sample);
const csharpCwd = (sample) => join(root, "samples/csharp", sample, "perf");
const tsCwd = (sample) => join(root, "samples/typescript", sample);

const rustTarget = (sample) => join(rustCwd(sample), "target");
const perfEntry = {
  typescript: (sample) => join(tsCwd(sample), "perf.ts"),
  rust: (sample) => join(rustCwd(sample), "src/bin/perf.rs"),
  csharp: (sample) => join(csharpCwd(sample), "Perf.csproj"),
};
const hasPerf = (sample, language) => existsSync(perfEntry[language](sample));

const compilers = {
  rust: (sample) => {
    const rust = spawnSync("cargo", ["build", "--release", "--quiet", "--bin", "perf"], {
      cwd: rustCwd(sample),
      encoding: "utf8",
      env: { ...process.env, CARGO_TARGET_DIR: rustTarget(sample) },
    });
    if ((rust.status ?? 1) !== 0) throw new Error(`cargo build ${sample}: ${rust.stderr || rust.stdout}`);
  },
  csharp: (sample) => {
    const csharp = spawnSync(
      "dotnet",
      ["build", "-c", "Release", "-p:CollectCoverage=false", "--nologo", "-v", "q"],
      { cwd: csharpCwd(sample), encoding: "utf8" },
    );
    if ((csharp.status ?? 1) !== 0) throw new Error(`dotnet build ${sample}: ${csharp.stderr || csharp.stdout}`);
  },
};

const compile = () => {
  for (const sample of samples)
    for (const language of languages)
      if (hasPerf(sample, language)) compilers[language]?.(sample);
};

const run = (sample, language, provider, strategy, url) => {
  const { PERF_READS: _omitReads, ...parent } = process.env;
  const env = {
    ...parent,
    PROVIDER: provider,
    DATASOURCE_URL: url,
    PERF_STRATEGY: strategy,
    PERF_ROWS: String(rows),
    PERF_CHUNK: String(chunk),
    PERF_RELATED: String(related),
    PERF_DATA: data[sample],
    ...(language === "rust" ? { CARGO_TARGET_DIR: rustTarget(sample) } : {}),
    PERF_PHASE: reading ? "read" : "write",
    ...(reading
      ? {
          PERF_READ_ITEMS: process.env.PERF_READ_ITEMS ?? "100",
          PERF_READ_ITERS: process.env.PERF_READ_ITERS ?? "5",
        }
      : {}),
  };
  const cwd =
    language === "typescript" ? tsCwd(sample) : language === "rust" ? rustCwd(sample) : csharpCwd(sample);
  const command =
    language === "typescript"
      ? [process.execPath, "--import", "tsx", "perf.ts"]
      : language === "rust"
        ? [join(rustTarget(sample), "release", "perf")]
        : ["dotnet", "run", "-c", "Release", "--no-build", "--project", "Perf.csproj", "-p:CollectCoverage=false"];
  const result = spawnSync(command[0], command.slice(1), { cwd, encoding: "utf8", env });
  const line = (result.stdout || "")
    .trim()
    .split(/\r?\n/)
    .filter((text) => text.startsWith("{"))
    .at(-1);
  if ((result.status ?? 1) !== 0 || !line)
    return {
      sample,
      language,
      provider,
      strategy,
      rows,
      ok: false,
      error: usefulError(result.stderr || result.stdout || "failed"),
    };
  return { ...JSON.parse(line), ok: true };
};

const writeAtomic = (name, text) => {
  const dest = join(artifacts, name);
  const temp = `${dest}.tmp`;
  writeFileSync(temp, text);
  renameSync(temp, dest);
};

const mergeCells = (fresh) => {
  const path = join(artifacts, "results.json");
  const sliced = ["PERF_SAMPLES", "PERF_LANGUAGES", "PERF_PROVIDERS", "PERF_STRATEGIES"].some(
    (name) => process.env[name],
  );
  if ((!reading && !sliced) || !existsSync(path) || process.env.PERF_REPLACE === "1") return fresh;
  const prior = JSON.parse(readFileSync(path, "utf8"));
  const key = (cell) => [cell.sample, cell.language, cell.provider, cell.strategy].join("\t");
  const by = new Map(prior.map((cell) => [key(cell), cell]));
  for (const cell of fresh) {
    const priorCell = by.get(key(cell));
    by.set(
      key(cell),
      reading && priorCell?.ok
        ? { ...priorCell, reads: cell.reads, ok: cell.ok, error: cell.error }
        : cell,
    );
  }
  return [...by.values()];
};

const languageName = { typescript: "TypeScript", rust: "Rust", csharp: "C#" };
const providerName = { sqlite: "SQLite", mysql: "MySQL", postgres: "Postgres" };
const sampleTitle = {
  "user-roles-simple-cli": "User roles, flat rows",
  "contacts-crud-enriched-medium-rest": "Contacts, parent plus children",
};
const readModes = [
  { key: "default", name: "Default" },
  { key: "hashset", name: "Hashset" },
  { key: "loadLevelOrder", name: "Level order" },
  { key: "flatToNested", name: "Flat to nested" },
];
const readShapes = [
  { key: "ids", name: "By id" },
  { key: "where", name: "By where" },
  { key: "firstName", name: "By first name" },
];

const fmt = (value) => Math.round(value).toLocaleString("en-US");

const report = (cells) => {
  cells = mergeCells(cells);
  mkdirSync(artifacts, { recursive: true });
  writeAtomic("results.json", `${JSON.stringify(cells, null, 2)}\n`);
  const cell = (sample, language, provider, strategy) =>
    cells.find(
      (item) =>
        item.sample === sample &&
        item.language === language &&
        item.provider === provider &&
        item.strategy === strategy,
    );
  const shown = (sample, language, provider, strategy) =>
    cell(sample, language, provider, strategy) ??
    (provider === "sqlite" && strategy === "procedure" ? cell(sample, language, provider, "batch") : undefined);
  const rate = (found, kind) => {
    if (!found) return "<td></td>";
    if (!found.ok) return `<td class="fail">${escape(found.error || "failed")}</td>`;
    const value = kind === "create" ? (found.createPerSec ?? found.rowsPerSec) : found.updatePerSec;
    if (value == null) return "<td></td>";
    return `<td class="num">${fmt(value)}</td>`;
  };
  const writeTable = (sample, kind) => {
    const body = languages
      .flatMap((language) =>
        providers.map((provider) => {
          const tds = strategies.map((strategy) => rate(shown(sample, language, provider, strategy), kind)).join("");
          return `<tr><th>${languageName[language] ?? language}</th><th>${providerName[provider] ?? provider}</th>${tds}</tr>`;
        }),
      )
      .join("");
    return `<table><thead><tr><th>Language</th><th>Provider</th><th class="num">Single</th><th class="num">Batch</th><th class="num">Procedure</th></tr></thead><tbody>${body}</tbody></table>`;
  };
  const batchSeries = (sample) =>
    providers.map((provider) => ({
      provider,
      values: languages.map((language) => {
        const found = shown(sample, language, provider, "batch");
        const value = found?.ok ? (found.createPerSec ?? found.rowsPerSec) : undefined;
        return value == null ? undefined : value;
      }),
    }));
  const bars = (series) => {
    const max = Math.max(1, ...series.flatMap((item) => item.values.filter((value) => value != null)));
    const legend = series
      .map((item) => `<span class="legend"><i class="${item.provider}"></i>${providerName[item.provider] ?? item.provider}</span>`)
      .join("");
    const groups = languages
      .map((language, index) => {
        const lines = series
          .map((item) => {
            const value = item.values[index];
            const width = value == null ? 0 : (value / max) * 100;
            return `<div class="bar"><i class="${item.provider}" style="width:${width}%"></i><em>${value == null ? "" : fmt(value)}</em></div>`;
          })
          .join("");
        return `<div class="group"><strong>${languageName[language] ?? language}</strong><div>${lines}</div></div>`;
      })
      .join("");
    return `<div class="chart"><div class="legend">${legend}</div>${groups}</div>`;
  };
  const readTable = (shape) => {
    const body = languages
      .flatMap((language) =>
        providers.map((provider) => {
          const found = cell("contacts-crud-enriched-medium-rest", language, provider, "batch");
          const tds = readModes
            .map((mode) => {
              if (!found) return "<td></td>";
              if (!found.ok) return `<td class="fail">${escape(found.error || "failed")}</td>`;
              const stat = found.reads?.[mode.key]?.[shape];
              if (!stat) return "<td></td>";
              return `<td class="num">${fmt(stat.perSec)}</td>`;
            })
            .join("");
          return `<tr><th>${languageName[language] ?? language}</th><th>${providerName[provider] ?? provider}</th>${tds}</tr>`;
        }),
      )
      .join("");
    const heads = readModes.map((mode) => `<th class="num">${mode.name}</th>`).join("");
    return `<table><thead><tr><th>Language</th><th>Provider</th>${heads}</tr></thead><tbody>${body}</tbody></table>`;
  };
  const readBars = () => {
    const modes = [
      { key: "default", name: "Default" },
      { key: "flatToNested", name: "Flat to nested" },
    ];
    const points = languages.flatMap((language) =>
      providers.map((provider) => ({ language, provider, found: cell("contacts-crud-enriched-medium-rest", language, provider, "batch") })),
    );
    const max = Math.max(
      1,
      ...points.flatMap((point) =>
        modes.map((mode) => point.found?.reads?.[mode.key]?.ids?.perSec).filter((value) => value != null),
      ),
    );
    const legend = modes.map((mode, index) => `<span class="legend"><i class="read${index}"></i>${mode.name}</span>`).join("");
    const groups = points
      .map((point) => {
        const lines = modes
          .map((mode, index) => {
            const value = point.found?.ok ? point.found.reads?.[mode.key]?.ids?.perSec : undefined;
            const width = value == null ? 0 : (value / max) * 100;
            return `<div class="bar"><i class="read${index}" style="width:${width}%"></i><em>${value == null ? "" : fmt(value)}</em></div>`;
          })
          .join("");
        return `<div class="group"><strong>${languageName[point.language] ?? point.language} ${providerName[point.provider] ?? point.provider}</strong><div>${lines}</div></div>`;
      })
      .join("");
    return `<div class="chart"><div class="legend">${legend}</div>${groups}</div>`;
  };
  const rowCount = cells.find((item) => item.rows)?.rows ?? rows;
  const chunkCount = cells.find((item) => item.strategy === "batch" && item.chunk)?.chunk ?? chunk;
  const readItems = process.env.PERF_READ_ITEMS ?? "100";
  const readIters = process.env.PERF_READ_ITERS ?? "5";
  const hasReads = cells.some((item) => item.reads);
  const sections = samples
    .map((sample) => {
      const title = sampleTitle[sample] ?? sample;
      const children =
        sample === "contacts-crud-enriched-medium-rest"
          ? `<p class="note">Each parent writes ${related} addresses, ${related} phones, and ${related} settings.</p>`
          : "";
      return `<h2 id="${sample}">${escape(title)}</h2>
${children}
<h3>Create, rows per second</h3>
${writeTable(sample, "create")}
${bars(batchSeries(sample))}
<p class="note">Batch create, rows per second.</p>
<h3>Update, rows per second</h3>
${writeTable(sample, "update")}`;
    })
    .join("\n");
  const reads = hasReads
    ? `<h2>Contacts reads, parents per second</h2>
<p class="note">Median of ${readIters} iterations of ${readItems} parents, after the batch write.</p>
<h3>By id, default and flat to nested</h3>
${readBars()}
${readShapes.map((shape) => `<h3>${shape.name}</h3>\n${readTable(shape.key)}`).join("\n")}`
    : "";
  writeAtomic(
    "index.html",
    `<!DOCTYPE html><html><head><meta charset="utf-8"><title>Bulk read and write performance</title>
<style>
body{font-family:system-ui,sans-serif;margin:2rem auto;max-width:52rem;color:#1c1c1c;background:#fff;line-height:1.45}
h1{font-size:1.5rem;font-weight:650;margin-bottom:.35rem}
h2{font-size:1.15rem;margin:2rem 0 .4rem}
h3{font-size:.95rem;margin:1.1rem 0 .35rem}
.note{color:#555;margin:.2rem 0 .8rem}
table{border-collapse:collapse;width:100%;margin:0 0 1rem}
th,td{border-bottom:1px solid #e4e4e4;padding:.4rem .7rem;text-align:left}
th.num,td.num{text-align:right;font-variant-numeric:tabular-nums}
td.fail{color:#8a1f1f}
.chart{margin:.25rem 0 .4rem}
.legend{display:flex;gap:1rem;color:#555;font-size:.85rem;margin-bottom:.45rem}
.legend i,.bar i{display:inline-block;height:.45rem}
.legend i{width:.75rem;margin-right:.35rem}
.group{display:grid;grid-template-columns:9.5rem 1fr;gap:.15rem .75rem;align-items:center;margin:.35rem 0}
.bar{display:grid;grid-template-columns:minmax(0,1fr) 4.5rem;gap:.45rem;align-items:center;margin:.12rem 0}
.bar i{height:.45rem;background:#4c78a8}
.bar em{font-style:normal;font-variant-numeric:tabular-nums;font-size:.85rem;color:#333}
.sqlite{background:#4c78a8}
.mysql{background:#e07a2f}
.postgres{background:#3d8b6e}
.read0{background:#4c78a8}
.read1{background:#8a8f98}
</style></head><body>
<h1>Bulk read and write performance</h1>
<p class="note">${rowCount.toLocaleString("en-US")} rows, chunk ${chunkCount.toLocaleString("en-US")}. SQLite has no stored procedure, so that column is the batch path. Rust and C# run in release. TypeScript runs through tsx.</p>
${sections}
${reads}
</body></html>
`,
  );
};

const usefulError = (text) => {
  const lines = String(text)
    .trim()
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
    .filter(
      (line) =>
        !/^Node\.js /.test(line) &&
        !/^npm /.test(line) &&
        !/^at /.test(line) &&
        line !== "---" &&
        line !== "{" &&
        line !== "}",
    );
  const named = lines.findLast(
    (line) =>
      /sqlMessage|Server error|Unhandled exception|ERROR [0-9A-Z]+ |Incorrect |Illegal mix|relation |syntax/i.test(
        line,
      ) && line !== "db error",
  );
  if (named) return named.slice(0, 400);
  return (lines.join(" ") || String(text).trim()).slice(-400) || "failed";
};

const escape = (text) =>
  String(text).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");

if (process.argv.includes("--report-only")) {
  report(JSON.parse(readFileSync(join(artifacts, "results.json"), "utf8")));
  process.stderr.write(`report ${join(artifacts, "index.html")}\n`);
  process.exit(0);
}

mkdirSync(artifacts, { recursive: true });
const data = writePerfData(join(artifacts, "data"), rows, related);
const composeServices = ["mysql", "postgres"].filter((name) => providers.includes(name));
const cells = [];
const saveStores = (stores) => writeAtomic("stores.json", `${JSON.stringify(stores, null, 2)}\n`);

if (reading) {
  if (!existsSync(storesPath)) throw new Error("run npm run test:perf first");
  const stores = JSON.parse(readFileSync(storesPath, "utf8"));
  if (!stores.cells?.length) throw new Error("run npm run test:perf first");
  compile();
  try {
    for (const service of composeServices) up(service, false);
    for (const store of stores.cells) {
      if (languages.length && !languages.includes(store.language)) continue;
      if (!hasPerf(store.sample, store.language)) continue;
      try {
        cells.push(run(store.sample, store.language, store.provider, store.strategy, store.url));
      } catch (error) {
        cells.push({
          ...store,
          rows: stores.rows ?? rows,
          ok: false,
          error: String(error.message || error),
        });
      }
      report(cells);
    }
  } catch (error) {
    process.stderr.write(`${error.message || error}\n`);
    process.exit(1);
  }
  report(cells);
  process.stderr.write(`report ${join(artifacts, "index.html")}\n`);
  if (cells.some((cell) => !cell.ok)) process.exit(1);
  process.exit(0);
}

down();
compile();
const stores = { rows, related, cells: [] };
try {
  for (const service of composeServices) up(service);
  for (const provider of providers)
    for (const sample of samples)
      for (const language of languages)
        for (const strategy of strategies) {
          if (!hasPerf(sample, language)) continue;
          const persist = keepStore(sample, strategy);
          const id = `${sample}_${language}_${provider}_${strategy}`.replaceAll(/[^a-z0-9_]/gi, "_");
          const isolated = isolate(provider, persist, id);
          try {
            const cell = run(sample, language, provider, strategy, isolated.url);
            cells.push(cell);
            if (persist && cell.ok) stores.cells.push({ sample, language, provider, strategy, url: isolated.url });
          } catch (error) {
            cells.push({
              sample,
              language,
              provider,
              strategy,
              rows,
              ok: false,
              error: String(error.message || error),
            });
          } finally {
            isolated.drop();
          }
          saveStores(stores);
          report(cells);
        }
} finally {
  saveStores(stores);
}
report(cells);
process.stderr.write(`report ${join(artifacts, "index.html")}\n`);
if (cells.some((cell) => !cell.ok)) process.exit(1);
