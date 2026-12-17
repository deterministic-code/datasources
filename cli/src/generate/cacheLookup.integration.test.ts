import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { DatasourceFactory, Native, Operator, SelectStatement, Where, type IConnection } from "@deterministic-code/datasources";
import { SqliteDriver } from "@deterministic-code/datasources-sqlite";
import { describe, expect, it } from "vitest";
import { deterministic } from "./DeterministicProvider.ts";
import { nodeFs } from "../io.ts";
import { writeEntries } from "./writeEntries.ts";
import type { Dialect } from "./GenerateRequest.ts";
import type { GenerateEntry } from "@deterministic-code/generators-common/generate-entry";

const repoRoot = join(dirname(fileURLToPath(import.meta.url)), "../../..");

const specFiles = {
  "types.yaml": `version: 1.0.0
types:
  - lookup:
      tags:
        - datasource_type
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
  - item_base:
      tags:
        - datasource_type
      fields:
        - id:
            type: integer
            is_id: true
        - lookup_id:
            references: lookup.id
        - title:
            type: string
  - item:
      tags:
        - view_type
      inherits: item_base
      union:
        - lookup
      extract:
        - lookup.name
      mapping:
        name: lookup_name
      fields: []
`,
  "datasource.yaml": `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type" || tag == "view_type"
types:
  - lookup:
      options:
        - readonly_lookup: true
        - cache_lookup: true
`,
  "datasource_seeds.yaml": `version: 1.0.0
seeds:
  - lookup:
      - id1:
          name: Home
      - id2:
          name: Work
`,
};

const settings = { "backend.datasources": "sqlite", "languages.typescript.casing.fields": "camel" };
const env = { INSTALLED_PROVIDERS: "sqlite" };

const request = (dialect: Dialect) => ({
  dialect,
  reader: memoryReader(specFiles),
  settings,
  env,
});

const textOf = (entries: GenerateEntry[], filename: string): string => {
  const entry = entries.find((item) => item.filename.endsWith(filename));
  if (entry === undefined || entry.kind !== "content" || entry.contents === undefined) throw new Error(`missing ${filename}`);
  return entry.contents;
};

const writeGenerated = async (dir: string, entries: GenerateEntry[]): Promise<void> => {
  await writeEntries(nodeFs, dir, entries);
};

const counting = (inner: IConnection): IConnection & { commands: number } => {
  const wrapped = {
    commands: 0,
    get provider() {
      return inner.provider;
    },
    get isOpen() {
      return inner.isOpen;
    },
    createCommand() {
      wrapped.commands += 1;
      return inner.createCommand();
    },
    open: () => inner.open(),
    close: () => inner.close(),
    startTransaction: (isolation?: Parameters<IConnection["startTransaction"]>[0]) => inner.startTransaction(isolation),
    [Symbol.asyncDispose]: () => inner.close(),
  };
  return wrapped;
};

const collect = async <T>(rows: AsyncIterable<T>): Promise<T[]> => {
  const out: T[] = [];
  for await (const row of rows) out.push(row);
  return out;
};

const statementsOf = (sql: string): string[] =>
  sql
    .split(";")
    .map((part) => part.trim())
    .filter((part) => part.length > 0);

const run = (command: string, args: string[], cwd: string): void => {
  const result = spawnSync(command, args, { cwd, encoding: "utf8", env: process.env });
  if (result.status !== 0) throw new Error(`${command} ${args.join(" ")}\n${result.stdout}\n${result.stderr}`);
};

describe("cache_lookup sqlite", () => {
  it(
    "reads seed rows in memory in typescript, csharp, and rust",
    async () => {
      const typescript = [
        ...(await deterministic.generateTypes(request("typescript"))),
        ...(await deterministic.generateSchema(request("typescript"))),
        ...(await deterministic.generateRepositories(request("typescript"))),
      ];
      expect(textOf(typescript, "lookupsRepository.ts")).toContain("private static readonly cached");
      const sql = [
        'CREATE TABLE "lookups" (id INTEGER PRIMARY KEY, name TEXT NOT NULL)',
        'CREATE TABLE "item_bases" (id INTEGER PRIMARY KEY, lookup_id INTEGER NOT NULL, title TEXT NOT NULL)',
      ].join("\nGO\n");

      const tsRoot = mkdtempSync(join(tmpdir(), "cache-lookup-ts-"));
      const generated = join(tsRoot, "generated");
      await writeGenerated(generated, typescript);

      DatasourceFactory.register("sqlite", new SqliteDriver());
      const ds = DatasourceFactory.create({
        PROVIDER: "sqlite",
        DATASOURCE_URL: "sqlite:///:memory:",
      });
      const raw = await ds.createConnection();
      await raw.open();
      const connection = counting(raw);
      const command = connection.createCommand();
      connection.commands = 0;
      for (const statement of statementsOf(sql)) await command.executeNative(new Native(statement));
      await command.executeNative(new Native('INSERT INTO "item_bases" (id, lookup_id, title) VALUES (1, 1, \'Ada\')'));
      connection.commands = 0;

      const lookupsUrl = pathToFileURL(join(generated, "repositories/lookupsRepository.ts")).href;
      const itemsUrl = pathToFileURL(join(generated, "repositories/itemsRepository.ts")).href;
      const { LookupsRepository } = await import(lookupsUrl);
      const { ItemsRepository } = await import(itemsUrl);
      const lookups = new LookupsRepository(connection);
      const all = await collect(lookups.read());
      expect(all.map((row: { name: string }) => row.name).sort()).toEqual(["Home", "Work"]);
      expect(connection.commands).toBe(0);
      const home = await lookups.readSingle(new Where(new Operator.Equals("name", "Home")));
      expect(home?.name).toBe("Home");
      const byId = await collect(lookups.read(new Where(new Operator.In("id", ["1"]))));
      expect(byId).toHaveLength(1);
      expect(byId[0]?.name).toBe("Home");
      expect(await lookups.readSingle(new Where(new Operator.Equals("name", "Missing")))).toBeUndefined();
      const fromSelect = await collect(
        lookups.read(new SelectStatement({ table: "Lookup", fields: ["id", "name"], where: new Where(new Operator.Equals("name", "Home")) })),
      );
      expect(fromSelect).toHaveLength(2);
      expect(connection.commands).toBe(0);

      const items = new ItemsRepository(connection);
      const item = await items.readSingle();
      expect(item?.title).toBe("Ada");
      expect(item?.lookupName).toBe("Home");
      expect(connection.commands).toBeGreaterThan(0);

      await runCsharp(sql);
      await runRust(sql);
    },
    180_000,
  );
});

const runCsharp = async (sql: string): Promise<void> => {
  const dir = mkdtempSync(join(tmpdir(), "cache-lookup-cs-"));
  const entries = [
    ...(await deterministic.generateTypes(request("csharp"))),
    ...(await deterministic.generateSchema(request("csharp"))),
    ...(await deterministic.generateRepositories(request("csharp"))),
  ];
  await writeGenerated(dir, entries);
  const datasources = join(repoRoot, "csharp/Datasources/Datasources.csproj");
  const sqlite = join(repoRoot, "csharp/Providers/Sqlite/Datasources.Sqlite.csproj");
  writeFileSync(
    join(dir, "CacheLookup.csproj"),
    `<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <ImplicitUsings>enable</ImplicitUsings>
    <Nullable>enable</Nullable>
    <NoWarn>CS8618</NoWarn>
  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="${datasources}" />
    <ProjectReference Include="${sqlite}" />
  </ItemGroup>
</Project>
`,
  );
  writeFileSync(
    join(dir, "Program.cs"),
    `using Datasources;
using Datasources.Sqlite;

internal static class Program
{
    sealed class CountingConnection(IConnection inner) : IConnection
    {
        public int Commands { get; set; }
        public string Provider => inner.Provider;
        public bool IsOpen => inner.IsOpen;
        public ICommand CreateCommand() { Commands++; return inner.CreateCommand(); }
        public Task Open() => inner.Open();
        public Task Close() => inner.Close();
        public Task<ITransaction> StartTransaction(IsolationLevel isolation = IsolationLevel.Serializable) => inner.StartTransaction(isolation);
    }

    static async Task<List<T>> Collect<T>(IAsyncEnumerable<T> rows)
    {
        var list = new List<T>();
        await foreach (var row in rows) list.Add(row);
        return list;
    }

    static async Task Main()
    {
        DatasourceFactory.Register("sqlite", new SqliteDriver());
        var ds = DatasourceFactory.Create(new Dictionary<string, string?> { ["PROVIDER"] = "sqlite", ["DATASOURCE_URL"] = "sqlite:///:memory:" });
        var inner = await ds.CreateConnection();
        await inner.Open();
        var connection = new CountingConnection(inner);
        var command = connection.CreateCommand();
        connection.Commands = 0;
${statementsOf(sql)
  .map((statement) => `        await command.Execute(new Native(${JSON.stringify(statement)}));`)
  .join("\n")}
        await command.Execute(new Native("INSERT INTO \\"item_bases\\" (id, lookup_id, title) VALUES (1, 1, 'Ada')"));
        connection.Commands = 0;
        var lookups = new LookupsRepository(connection);
        var all = await Collect(lookups.Read());
        if (all.Select(row => row.Name).OrderBy(name => name).ToArray() is not ["Home", "Work"]) throw new Exception("cached read");
        if (connection.Commands != 0) throw new Exception("lookup command");
        var home = await lookups.ReadSingle(new Where(new Datasources.Operator.Equals("Name", "Home")));
        if (home?.Name != "Home") throw new Exception("where name");
        var byId = await Collect(lookups.Read(new Where(new Datasources.Operator.In("Id", new List<Value> { 1 }))));
        if (byId.Count != 1 || byId[0].Name != "Home") throw new Exception("where id");
        if (await lookups.ReadSingle(new Where(new Datasources.Operator.Equals("Name", "Missing"))) is not null) throw new Exception("missing");
        var fromSelect = await Collect(lookups.Read(new SelectStatement(new() { Table = "Lookup", Fields = ["Id", "Name"], Where = new Where(new Datasources.Operator.Equals("Name", "Home")) })));
        if (fromSelect.Count != 2) throw new Exception("select statement");
        if (connection.Commands != 0) throw new Exception("lookup command after where");
        var items = new ItemsRepository(connection);
        var item = await items.ReadSingle();
        if (item?.Title != "Ada" || item.LookupName != "Home") throw new Exception("fill");
        if (connection.Commands == 0) throw new Exception("item command");
    }
}
`,
  );
  run("dotnet", ["run", "--nologo", "-v", "q"], dir);
};

const runRust = async (sql: string): Promise<void> => {
  const dir = mkdtempSync(join(tmpdir(), "cache-lookup-rs-"));
  mkdirSync(join(dir, "src"), { recursive: true });
  mkdirSync(join(dir, ".cargo"), { recursive: true });
  const entries = [
    ...(await deterministic.generateTypes(request("rust"))),
    ...(await deterministic.generateSchema(request("rust"))),
    ...(await deterministic.generateRepositories(request("rust"))),
  ];
  await writeGenerated(join(dir, "generated"), entries);
  writeFileSync(
    join(dir, "src/lib.rs"),
    `#![allow(non_snake_case)]
#[path = "../generated/mod.rs"]
mod generated_mod;
pub use generated_mod::*;
`,
  );
  writeFileSync(
    join(dir, ".cargo/config.toml"),
    `[resolver]\nincompatible-rust-versions = "fallback"\n`,
  );
  const datasources = join(repoRoot, "rust/datasources").replaceAll("\\", "/");
  const sqlite = join(repoRoot, "rust/providers/sqlite").replaceAll("\\", "/");
  writeFileSync(
    join(dir, "Cargo.toml"),
    `[package]
name = "cache_lookup_check"
version = "0.0.0"
edition = "2021"
publish = false

[dependencies]
datasources = { path = "${datasources}" }
datasources-sqlite = { path = "${sqlite}" }
futures-util = { version = "0.3", default-features = false, features = ["std"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
`,
  );
  const creates = statementsOf(sql)
    .map((statement) => `    command.execute_native(&datasources::Native::new(${JSON.stringify(statement)}), None).await?;`)
    .join("\n");
  writeFileSync(
    join(dir, "src/main.rs"),
    `use datasources::{
    async_trait, Command, Connection, IsolationLevel, Native, Operator, Result, SelectStatement,
    SelectStatementOptions, Transaction, Value, Where,
};
use datasources_sqlite::SqliteDriver;
use futures_util::TryStreamExt;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct Counting {
    inner: Arc<dyn Connection>,
    commands: Arc<AtomicUsize>,
}

#[async_trait]
impl Connection for Counting {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn provider(&self) -> &str {
        self.inner.provider()
    }
    fn is_open(&self) -> bool {
        self.inner.is_open()
    }
    fn create_command(&self) -> Arc<dyn Command> {
        self.commands.fetch_add(1, Ordering::SeqCst);
        self.inner.create_command()
    }
    async fn open(&self) -> Result<()> {
        self.inner.open().await
    }
    async fn close(&self) -> Result<()> {
        self.inner.close().await
    }
    async fn start_transaction(&self, isolation: Option<IsolationLevel>) -> Result<Arc<dyn Transaction>> {
        self.inner.start_transaction(isolation).await
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    datasources::register("sqlite", Arc::new(SqliteDriver));
    let ds = datasources::create(Some(&HashMap::from([
        ("PROVIDER".into(), "sqlite".into()),
        ("DATASOURCE_URL".into(), "sqlite:///:memory:".into()),
    ])))?;
    let inner = ds.create_connection().await?;
    inner.open().await?;
    let commands = Arc::new(AtomicUsize::new(0));
    let connection = Arc::new(Counting {
        inner,
        commands: Arc::clone(&commands),
    }) as Arc<dyn Connection>;
    let command = connection.create_command();
    commands.store(0, Ordering::SeqCst);
${creates}
    command.execute_native(&Native::new("INSERT INTO \\"item_bases\\" (id, lookup_id, title) VALUES (1, 1, 'Ada')"), None).await?;
    commands.store(0, Ordering::SeqCst);
    let lookups = cache_lookup_check::repositories::lookupsRepository::LookupsRepository::new(Arc::clone(&connection))?;
    let all = lookups.read(None, None).try_collect::<Vec<_>>().await?;
    let mut names: Vec<_> = all.iter().map(|row| row.name.clone()).collect();
    names.sort();
    if names != ["Home".to_string(), "Work".to_string()] {
        return Err(datasources::DatasourceError::message("cached read"));
    }
    if commands.load(Ordering::SeqCst) != 0 {
        return Err(datasources::DatasourceError::message("lookup command"));
    }
    let home = lookups
        .read_single_where(&Where::new(Operator::equals("name", "Home")), None)
        .await?;
    if home.as_ref().map(|row| row.name.as_str()) != Some("Home") {
        return Err(datasources::DatasourceError::message("where name"));
    }
    let by_id = lookups
        .read_where(&Where::new(Operator::in_list("id", vec![Value::from(1)])), None)
        .try_collect::<Vec<_>>()
        .await?;
    if by_id.len() != 1 || by_id[0].name != "Home" {
        return Err(datasources::DatasourceError::message("where id"));
    }
    if lookups
        .read_single_where(&Where::new(Operator::equals("name", "Missing")), None)
        .await?
        .is_some()
    {
        return Err(datasources::DatasourceError::message("missing"));
    }
    let home_where = Where::new(Operator::equals("name", "Home"));
    let select = SelectStatement::new(SelectStatementOptions {
        where_clause: Some(&home_where),
        ..SelectStatementOptions::new("Lookup", &["id", "name"])
    });
    let from_select = lookups.read(Some(&select), None).try_collect::<Vec<_>>().await?;
    if from_select.len() != 2 {
        return Err(datasources::DatasourceError::message("select statement"));
    }
    if commands.load(Ordering::SeqCst) != 0 {
        return Err(datasources::DatasourceError::message("lookup command after where"));
    }
    let items = cache_lookup_check::repositories::itemsRepository::ItemsRepository::new(Arc::clone(&connection))?;
    let item = items.read_single(None, None).await?.expect("item");
    if item.title != "Ada" || item.lookup_name != "Home" {
        return Err(datasources::DatasourceError::message(format!(
            "fill title={} name={}",
            item.title, item.lookup_name
        )));
    }
    let typed_commands = commands.load(Ordering::SeqCst);
    if typed_commands == 0 {
        return Err(datasources::DatasourceError::message("item command"));
    }
    let lookup_rows = cache_lookup_check::repositories::lookupsRepository::lookups_row_repository(Arc::clone(&connection))?;
    commands.store(0, Ordering::SeqCst);
    let row_all = lookup_rows.read(None, None).try_collect::<Vec<_>>().await?;
    let mut row_names: Vec<_> = row_all.iter().map(|row| row.name.clone()).collect();
    row_names.sort();
    if row_names != ["Home".to_string(), "Work".to_string()] {
        return Err(datasources::DatasourceError::message("cached row read"));
    }
    let home_rows = lookup_rows
        .read_where(&Where::new(Operator::equals("name", "Home")), None)
        .try_collect::<Vec<_>>()
        .await?;
    if home_rows.len() != 1 {
        return Err(datasources::DatasourceError::message("cached row where"));
    }
    if commands.load(Ordering::SeqCst) != 0 {
        return Err(datasources::DatasourceError::message("lookup row command"));
    }
    let item_rows = cache_lookup_check::repositories::itemsRepository::items_row_repository(connection)?;
    commands.store(0, Ordering::SeqCst);
    let row_item = item_rows.read_single(None, None).await?.expect("row item");
    if row_item.get("title") != Some(&Value::Text("Ada".into()))
        || row_item.get("lookup_name") != Some(&Value::Text("Home".into()))
    {
        return Err(datasources::DatasourceError::message(format!("row fill {row_item:?}")));
    }
    if commands.load(Ordering::SeqCst) != typed_commands {
        return Err(datasources::DatasourceError::message(format!(
            "row commands {} typed {typed_commands}",
            commands.load(Ordering::SeqCst)
        )));
    }
    Ok(())
}
`,
  );
  const result = spawnSync("cargo", ["run", "--quiet"], {
    cwd: dir,
    encoding: "utf8",
    env: { ...process.env, CARGO_TARGET_DIR: join(tmpdir(), "datasources-cache-lookup-rs-target") },
  });
  if (result.status !== 0) throw new Error(`cargo run\n${result.stdout}\n${result.stderr}`);
};
