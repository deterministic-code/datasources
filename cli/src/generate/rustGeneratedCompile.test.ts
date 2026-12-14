import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { spawn } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { tmpdir } from "node:os";
import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { beforeAll, describe, expect, it } from "vitest";
import { deterministic } from "./DeterministicProvider.ts";
import type { Dialect } from "./GenerateRequest.ts";

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = join(here, "../../..");
const crateRoot = join(tmpdir(), "datasources-rust-generated-compile");
const targetDir = join(crateRoot, "target");
const datasourcesPath = join(repoRoot, "rust/datasources").replaceAll("\\", "/");
const sqlitePath = join(repoRoot, "rust/providers/sqlite").replaceAll("\\", "/");
const restDir = join(repoRoot, "samples/contacts-crud-enriched-medium-rest-shared/deterministic");
const qsDir = join(repoRoot, "quick_starts/contacts_cli/shared/deterministic");

const yaml = (types: string): Record<string, string> => ({
  "types.yaml": `version: 1.0.0\ntypes:\n${types}`,
  "datasource.yaml": `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types: []
`,
});

const field = (name: string, extra = "type: string"): string => `        - ${name}:\n            ${extra}`;

const entity = (name: string, fields: string, tags = "[datasource_type]"): string =>
  `  - ${name}:\n      tags: ${tags}\n      fields:\n${fields}\n`;

const idName = (name = "name"): string => `${field("id", "type: integer\n            is_id: true")}\n${field(name)}`;

const restYaml = (name: string): string => readFileSync(join(restDir, name), "utf8");

const typeEntries = (text: string): string => {
  const i = text.search(/\ntypes:\n/);
  return i === -1 ? "" : text.slice(i + "\ntypes:\n".length).replace(/\n+$/, "");
};

const restFiles = (): Record<string, string> => ({
  "types.yaml": `version: 1.0.0\ntypes:\n${typeEntries(restYaml("base.yaml"))}\n${typeEntries(restYaml("lookups.yaml"))}\n${typeEntries(restYaml("types.yaml"))}\n`,
  "datasource.yaml": restYaml("datasource.sqlite.yaml"),
  "datasource.sqlite.yaml": restYaml("datasource.sqlite.yaml"),
  "datasource.mysql.yaml": restYaml("datasource.mysql.yaml"),
  "datasource.postgres.yaml": restYaml("datasource.postgres.yaml"),
  "datasource_seeds.yaml": restYaml("datasource_seeds.yaml"),
});

const qsFiles = (): Record<string, string> => ({
  "types.yaml": readFileSync(join(qsDir, "types.yaml"), "utf8"),
  "datasource.yaml": readFileSync(join(qsDir, "datasource.yaml"), "utf8"),
  "settings.yaml": readFileSync(join(qsDir, "settings.yaml"), "utf8"),
});

const requestOf = (files: Record<string, string>, settings: Record<string, string> = {}) => ({
  dialect: "rust" as Dialect,
  reader: memoryReader(files),
  settings: { "backend.datasources": "sqlite", ...settings },
  env: { INSTALLED_PROVIDERS: "sqlite" },
});

const ident = (stem: string): string => (/^[A-Za-z_][A-Za-z0-9_]*$/.test(stem) ? stem : stem.replaceAll("-", "_"));

const typesMod = (filenames: string[]): string => {
  const entries = filenames.map((filename) => {
    const stem = filename.replace(/^.*\//, "").replace(/\.rs$/, "");
    const name = ident(stem);
    return { name, path: `#[path = "${filename}"]\npub mod ${name};\n` };
  });
  return `#![allow(dead_code, unused_imports, non_snake_case)]\n${entries.flatMap((entry) => [entry.path, `pub use ${entry.name}::*;\n`]).join("")}`;
};

const writeCrate = (
  crateDir: string,
  entries: { kind: string; filename: string; contents?: string }[],
  typesOnly: boolean,
): Record<string, string> => {
  mkdirSync(join(crateDir, "src"), { recursive: true });
  mkdirSync(join(crateDir, ".cargo"), { recursive: true });
  writeFileSync(
    join(crateDir, ".cargo/config.toml"),
    `[resolver]\nincompatible-rust-versions = "fallback"\n`,
  );
  writeFileSync(
    join(crateDir, "Cargo.toml"),
    `[package]\nname = "generated_compile"\nversion = "0.0.0"\nedition = "2021"\npublish = false\n\n[dependencies]\ndatasources = { path = "${datasourcesPath}" }\n\n[lints.rust]\nwarnings = "deny"\n`,
  );
  const texts: Record<string, string> = {};
  for (const entry of entries) {
    if (entry.kind !== "content" || entry.contents === undefined) continue;
    texts[entry.filename] = entry.contents;
    const path = join(crateDir, "generated", entry.filename);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, entry.contents);
  }
  if (typesOnly) {
    const typeFiles = Object.keys(texts).filter(
      (name) => name.endsWith(".rs") && name.includes("types/") && !name.includes("/repositories/"),
    );
    writeFileSync(join(crateDir, "generated/mod.rs"), typesMod(typeFiles));
  }
  writeFileSync(
    join(crateDir, "src/lib.rs"),
    `#[path = "../generated/mod.rs"]\nmod generated_mod;\npub use generated_mod::*;\n`,
  );
  return texts;
};

let cargoQueue: Promise<void> = Promise.resolve();

const cargo = (args: string[], crateDir: string): Promise<void> => {
  const run = (): Promise<void> =>
    new Promise((resolve, reject) => {
      const child = spawn("cargo", args, {
        cwd: crateDir,
        env: { ...process.env, CARGO_TARGET_DIR: targetDir },
      });
      let text = "";
      child.stdout?.on("data", (chunk: Buffer) => {
        text += chunk.toString();
      });
      child.stderr?.on("data", (chunk: Buffer) => {
        text += chunk.toString();
      });
      child.on("error", reject);
      child.on("close", (status) => {
        if (status === 0) resolve();
        else reject(new Error(text || `cargo exited ${status}`));
      });
    });
  const next = cargoQueue.then(run, run);
  cargoQueue = next.then(
    () => undefined,
    () => undefined,
  );
  return next;
};

const cargoCheck = (crateDir: string): Promise<void> => cargo(["check"], crateDir);

const cargoTest = (crateDir: string, testName: string): Promise<void> =>
  cargo(["test", "--test", testName, "--", "--exact", testName], crateDir);

const generateCrate = async (
  files: Record<string, string>,
  settings: Record<string, string> = {},
  typesOnly = false,
): Promise<{ texts: Record<string, string>; crateDir: string }> => {
  const crateDir = join(crateRoot, `${process.hrtime.bigint()}`);
  const request = requestOf(files, settings);
  const types = await deterministic.generateTypes(request);
  const schema = typesOnly ? [] : await deterministic.generateSchema(request);
  const repos = typesOnly ? [] : await deterministic.generateRepositories(request);
  const texts = writeCrate(crateDir, [...types, ...schema, ...repos], typesOnly);
  await cargoCheck(crateDir);
  return { texts, crateDir };
};

const generate = async (
  files: Record<string, string>,
  settings: Record<string, string> = {},
  typesOnly = false,
): Promise<Record<string, string>> => (await generateCrate(files, settings, typesOnly)).texts;

const textOf = (texts: Record<string, string>, filename: string): string => {
  const key = Object.keys(texts).find((name) => name.endsWith(filename));
  if (key === undefined) throw new Error(`missing ${filename}`);
  return texts[key] ?? "";
};

const account = {
  "types.yaml": `version: 1.0.0
types:
  - account:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - version:
            type: integer
        - name:
            type: string
`,
  "datasource.yaml": `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types:
  - account:
      fields:
        - version:
            is_optimistic_concurrency: true
`,
};

const stamp = {
  "types.yaml": `version: 1.0.0
types:
  - stamp:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - version:
            type: binary
`,
  "datasource.yaml": `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types:
  - stamp:
      fields:
        - version:
            is_optimistic_concurrency: true
`,
};

describe("generated rust compiles", { timeout: 120_000 }, () => {
  beforeAll(() => {
    rmSync(targetDir, { recursive: true, force: true });
  });
  it(
    "types",
    async () => {
      await generate(
        yaml(
          entity(
            "address",
            field("city"),
            "[view_type]",
          ) +
            entity(
              "contact",
              `${idName()}\n${field("created", "type: datetime")}\n${field("guid", "type: uuid")}\n${field("note", "type: string\n            is_nullable: true")}\n${field("addresses", "type: address[]")}`,
              "[view_type]",
            ),
        ),
        {},
        true,
      );
    },
    30_000,
  );

  it("boxes a nullable self-typed parent field", async () => {
    const texts = await generate(
      {
        "types.yaml": `version: 1.0.0
types:
  - category_base:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - parent_id:
            references: category_base.id
            is_nullable: true
        - name:
            type: string
  - category:
      tags: [view_type]
      inherits: category_base
      fields:
        - parent:
            type: category
            references: category_base.parent_id
            is_nullable: true
`,
        "datasource.yaml": `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types: []
`,
      },
      {},
      true,
    );
    expect(textOf(texts, "types/view/category.rs")).toContain("pub parent: Option<Box<Category>>");
    expect(textOf(texts, "types/view/category.rs")).not.toContain("pub parent: Option<Category>");
  });

  it("plain", async () => {
    const texts = await generate(yaml(entity("contact", idName())));
    expect(textOf(texts, "contactsRepository.rs")).toContain("pub struct ContactsRepository");
    expect(textOf(texts, "repositoryRegistry.rs")).toContain("fn contacts(");
  });

  it("omits an ignored type from the crate", async () => {
    const texts = await generate({
      ...yaml(entity("contact", idName()) + entity("unused_note", idName())),
      "ignore.yaml": "ignore-types:\n  - unused_note: all\n",
    });
    expect(Object.keys(texts).some((name) => /unused_?note/i.test(name))).toBe(false);
    expect(textOf(texts, "contactsRepository.rs")).toContain("pub struct ContactsRepository");
    expect(textOf(texts, "repositoryRegistry.rs")).not.toContain("unused_note");
  });

  it("two-argument update and delete compile when ICRUDRepository is in scope", async () => {
    const { texts, crateDir } = await generateCrate(yaml(entity("contact", idName())));
    expect(textOf(texts, "contactsRepository.rs")).toContain(
      'datasources::forward_repository!(crud ContactsRepository, Contact, "Contact");',
    );
    writeFileSync(
      join(crateDir, "src/lib.rs"),
      `#[path = "../generated/mod.rs"]
mod generated_mod;
pub use generated_mod::*;
use datasources::ICRUDRepository;
use generated_mod::repositories::contactsRepository::ContactsRepository;

#[allow(dead_code)]
async fn two_arg(repo: &ContactsRepository, item: Contact) -> datasources::Result<datasources::Response> {
    repo.update(item.clone(), None).await?;
    repo.delete(item, None).await
}

#[allow(dead_code)]
async fn three_arg_dyn(
    repo: std::sync::Arc<dyn ICRUDRepository<Contact>>,
    item: Contact,
) -> datasources::Result<datasources::Response> {
    repo.update(item.clone(), None, None).await?;
    repo.delete(item, None, None).await
}
`,
    );
    await cargoCheck(crateDir);
  });

  it("list", async () => {
    const texts = await generate(
      yaml(
        entity(
          "contact",
          `${idName()}\n${field("addresses", "type: address[]\n            references: address.contact_id")}`,
        ) +
          entity(
            "address",
            `${idName("city")}\n${field("contact_id", "references: contact.id")}`,
          ),
      ),
    );
    expect(textOf(texts, "contactsRepository.rs")).toContain("pub struct ContactsRepository");
    expect(textOf(texts, "contactsRepository.rs")).toContain(
      'datasources::forward_repository!(crud ContactsRepository, Contact, "Contact");',
    );
    expect(textOf(texts, "contactsRepository.rs")).not.toContain("ReadInput");
    expect(textOf(texts, "contactsRepository.rs")).toContain("pub address: AddressesRepository");
    expect(textOf(texts, "contactsRepository.rs")).toContain("Ok(Self { inner: Arc::new(repo), address })");
    expect(textOf(texts, "contactsRepository.rs")).toContain("EnrichmentPropertyType::List");
  });

  it("object", async () => {
    const texts = await generate(
      yaml(
        entity("source", idName()) +
          `  - contact:
      tags: [datasource_type, view_type]
      union:
        - source
      extract:
        - source.name
      mapping:
        name: source_name
      fields:
        - id:
            type: integer
            is_id: true
        - source_id:
            references: source.id
        - title:
            type: string
`,
      ),
    );
    expect(textOf(texts, "contactsRepository.rs")).toContain("EnrichmentPropertyType::Object");
    expect(textOf(texts, "contactsRepository.rs")).not.toMatch(/read_properties = vec!\[[^\]]*source_name/);
    expect(textOf(texts, "contactsRepository.rs")).toContain('Enrichment::new("source_name"');
  });

  it("dictionary", async () => {
    const texts = await generate(
      yaml(
        entity(
          "contact",
          `${idName()}\n${field("settings", "type: setting_map{}\n            references: setting.contact_id")}`,
        ) +
          entity(
            "setting",
            `${idName("key")}\n${field("contact_id", "references: contact.id")}\n${field("value")}`,
          ) +
          `  - setting_map:
      tags: [view_type]
      inherits: dictionary
      fields:
        - key:
            type: string
            references: setting.key
        - value:
            type: string
`,
      ),
    );
    expect(textOf(texts, "contactsRepository.rs")).toContain("EnrichmentPropertyType::Dictionary");
  });

  it("linked", async () => {
    const texts = await generate(
      yaml(
        entity("contact", idName()) +
          `  - group:
      tags: [datasource_type, view_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
        - members:
            type: contact[]
            references: group_member.group_id
` +
          `  - group_member:
      tags: [datasource_type, many_to_many]
      fields:
        - id:
            type: integer
            is_id: true
        - contact_id:
            references: contact.id
        - group_id:
            references: group.id
`,
      ),
    );
    expect(textOf(texts, "groupsRepository.rs")).toContain("add_linked");
  });

  it("graph", async () => {
    const texts = await generate(
      yaml(
        entity("node", idName("value")) +
          `  - node_edge:
      tags: [datasource_type, many_to_many]
      fields:
        - from_node_id:
            references: node.id
        - to_node_id:
            references: node.id
  - node_graph:
      tags: [view_type, graph, readonly_lookup]
      inherits: node
      fields:
        - edges:
            type: node_graph[]
            references: node_edge.from_node_id
`,
      ),
    );
    expect(textOf(texts, "nodeGraphsRepository.rs")).toContain("GraphReadonlyEnrichmentStrategy::new(Arc::clone(&node_edge))");
  });

  it("optimistic increment", async () => {
    const texts = await generate(account);
    expect(textOf(texts, "accountsRepository.rs")).toContain("pub struct AccountsRepository");
    expect(textOf(texts, "accountsRepository.rs")).not.toContain("AccountOptimistic");
  });

  it("optimistic stamp", async () => {
    const texts = await generate(stamp);
    expect(textOf(texts, "stampsRepository.rs")).toContain("pub struct StampsRepository");
    expect(textOf(texts, "stampsRepository.rs")).not.toContain("StampOptimistic");
  });

  it("file names snake", async () => {
    const texts = await generate(yaml(entity("contact", idName())), { "languages.rust.casing.file_names": "snake" });
    expect(texts["repositories/contacts_repository.rs"]).toBeDefined();
    expect(textOf(texts, "repositories/mod.rs")).toContain("pub mod contacts_repository;");
    expect(textOf(texts, "schemas/mod.rs")).toContain("pub use contact_schema::contact_schema;");
  });

  it("file names kebab", async () => {
    const texts = await generate(yaml(entity("contact", idName())), { "languages.rust.casing.file_names": "kebab" });
    expect(texts["repositories/contacts-repository.rs"]).toBeDefined();
    expect(textOf(texts, "repositories/mod.rs")).toContain('#[path = "contacts-repository.rs"]');
    expect(textOf(texts, "repositories/mod.rs")).toContain("pub mod contacts_repository;");
  });

  it("fields snake", async () => {
    const texts = await generate(
      yaml(
        entity(
          "contact",
          `${idName()}\n${field("addresses", "type: address[]\n            references: address.contact_id")}`,
        ) + entity("address", `${idName("city")}\n${field("contact_id", "references: contact.id")}`),
      ),
      { "languages.rust.casing.fields": "snake" },
    );
    expect(textOf(texts, "contactsRepository.rs")).toContain("AddressesRepository::new");
    expect(textOf(texts, "contactsRepository.rs")).toContain("addresses_row_repository");
  });

  it("fields camel", async () => {
    const texts = await generate(
      yaml(
        entity(
          "contact",
          `${idName()}\n${field("addresses", "type: address[]\n            references: address.contact_id")}`,
        ) + entity("address", `${idName("city")}\n${field("contact_id", "references: contact.id")}`),
      ),
      { "languages.rust.casing.fields": "camel" },
    );
    expect(textOf(texts, "contactsRepository.rs")).toContain("AddressesRepository::new");
    expect(textOf(texts, "contactsRepository.rs")).toContain("addressesRowRepository");
  });

  it("pluralizes registry methods and tables", async () => {
    const texts = await generate(
      yaml(
        entity("contact", idName()) +
          entity("address", idName()) +
          entity("category", idName()) +
          entity("person", idName()) +
          entity("notification_type", idName()) +
          entity("phone_label", idName()),
      ),
    );
    const registry = textOf(texts, "repositoryRegistry.rs");
    expect(registry).toContain("fn contacts(");
    expect(registry).toContain("fn addresses(");
    expect(registry).toContain("fn categories(");
    expect(registry).toContain("fn people(");
    expect(registry).toContain("fn notification_types(");
    expect(registry).toContain("fn phone_labels(");
    expect(textOf(texts, "contactsRepository.rs")).toContain('"contacts"');
    expect(textOf(texts, "addressesRepository.rs")).toContain('"addresses"');
    expect(textOf(texts, "categoriesRepository.rs")).toContain('"categories"');
    expect(textOf(texts, "peopleRepository.rs")).toContain('"people"');
    expect(textOf(texts, "notificationTypesRepository.rs")).toContain('"notification_types"');
    expect(textOf(texts, "phoneLabelsRepository.rs")).toContain('"phone_labels"');
  });

  it("keeps registry plurals when table names are not pluralized", async () => {
    const texts = await generate(
      yaml(entity("contact", idName()) + entity("notification_type", idName())),
      { "datasource.pluralize_datatable_names": "false" },
    );
    expect(textOf(texts, "repositoryRegistry.rs")).toContain("fn contacts(");
    expect(textOf(texts, "repositoryRegistry.rs")).toContain("fn notification_types(");
    expect(textOf(texts, "contactsRepository.rs")).toContain('"contact"');
    expect(textOf(texts, "notificationTypesRepository.rs")).toContain('"notification_type"');
  });

  it(
    "REST contacts",
    async () => {
      const texts = await generate(restFiles(), { "languages.typescript.casing.fields": "camel" });
      expect(textOf(texts, "contactsRepository.rs")).toContain(
        "Ok(Self { inner: Arc::new(repo), address, phone, contact_settings, contact_preferences, contact_source })",
      );
      expect(textOf(texts, "repositoryRegistry.rs")).toContain("fn contacts(");
    },
    60_000,
  );

  it(
    "QS contacts",
    async () => {
      const texts = await generate(qsFiles());
      expect(textOf(texts, "repositoryRegistry.rs")).toContain("fn contacts(");
      expect(textOf(texts, "contactsRepository.rs")).toMatch(/Ok\(Self \{ inner: Arc::new\(repo\), /);
    },
    60_000,
  );

  it(
    "dictionary children persist database uuid defaults",
    async () => {
    const { texts, crateDir } = await generateCrate(
      yaml(
        entity(
          "contact",
          `${idName()}\n${field("settings", "type: setting_map{}\n            references: setting.contact_id")}`,
        ) +
          entity(
            "setting",
            `${idName("key")}\n${field("uuid", "type: uuid\n            default_value: NewId")}\n${field("created", "type: datetime\n            default_value: UtcNow")}\n${field("version", "type: binary\n            default_value: Hex('00')")}\n${field("contact_id", "references: contact.id")}\n${field("value")}`,
          ) +
          `  - setting_map:
      tags: [view_type]
      inherits: dictionary
      fields:
        - key:
            type: string
            references: setting.key
        - value:
            type: string
`,
      ),
    );
    expect(textOf(texts, "settingsRepository.rs")).toContain(
      'datasources::forward_repository!(crud SettingsRepository, Setting, "Setting");',
    );
    writeFileSync(
      join(crateDir, "Cargo.toml"),
      `[package]
name = "generated_compile"
version = "0.0.0"
edition = "2021"
publish = false

[dependencies]
datasources = { path = "${datasourcesPath}" }
datasources-sqlite = { path = "${sqlitePath}" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }

[lints.rust]
warnings = "deny"
`,
    );
    mkdirSync(join(crateDir, "tests"), { recursive: true });
    writeFileSync(
      join(crateDir, "tests/dictionary_uuid.rs"),
      `use datasources::{BuiltDatasource, Datasource, ICRUDRepository, IReadonlyRepository, Native, Operator, Row, Value, Where};
use datasources_sqlite::SqliteDriver;
use generated_compile::repositories::contactsRepository::ContactsRepository;
use generated_compile::repositories::settingsRepository::SettingsRepository;
use generated_compile::Contact;
use std::collections::HashMap;
use std::sync::Arc;

fn cells(pairs: &[(&str, Value)]) -> Row {
    pairs.iter().map(|(key, value)| ((*key).to_string(), value.clone())).collect()
}

#[tokio::test]
async fn dictionary_uuid() {
    let datasource = BuiltDatasource::new(
        "sqlite",
        Arc::new(SqliteDriver),
        Some(HashMap::from([(
            "DATASOURCE_URL".into(),
            "sqlite:///:memory:".into(),
        )])),
    );
    let connection = datasource.create_connection().await.unwrap();
    connection.open().await.unwrap();
    let uuid_default = "(lower(hex(randomblob(4))) || '-' || lower(hex(randomblob(2))) || '-4' || substr(lower(hex(randomblob(2))), 2) || '-' || substr('89ab', abs(random()) % 4 + 1, 1) || substr(lower(hex(randomblob(2))), 2) || '-' || lower(hex(randomblob(6))))";
    for sql in [
        "CREATE TABLE contacts (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL)",
        &format!("CREATE TABLE settings (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT NOT NULL UNIQUE DEFAULT {uuid_default}, created TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')), version BLOB NOT NULL DEFAULT X'00', contact_id INTEGER NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL)"),
    ] {
        connection
            .create_command()
            .execute_native(&Native::new(sql), None)
            .await
            .unwrap();
    }
    let contacts = ContactsRepository::new(Arc::clone(&connection)).unwrap();
    let saved = contacts.create(Contact { name: "Ada".into(), ..Default::default() }).await.unwrap();
    let settings = SettingsRepository::new(connection).unwrap();
    let parent = Value::Int(saved.id as i64);
    ICRUDRepository::create_row(&settings, cells(&[("contact_id", parent.clone()), ("key", Value::from("a")), ("value", Value::from("1"))])).await.unwrap();
    ICRUDRepository::create_row(&settings, cells(&[("contact_id", parent), ("key", Value::from("b")), ("value", Value::from("2"))])).await.unwrap();
    let first = IReadonlyRepository::read_single_where(&settings, &Where::new(Operator::equals("key", "a")), None).await.unwrap().expect("a");
    let second = IReadonlyRepository::read_single_where(&settings, &Where::new(Operator::equals("key", "b")), None).await.unwrap().expect("b");
    assert_ne!(first.uuid, datasources::uuid::Uuid::nil());
    assert_ne!(second.uuid, datasources::uuid::Uuid::nil());
    assert_ne!(first.uuid, second.uuid);
    assert!(first.created.timestamp() > 0);
    assert!(second.created.timestamp() > 0);
}
`,
    );
    await cargoTest(crateDir, "dictionary_uuid");
    },
    120_000,
  );

});
