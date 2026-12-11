import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { tmpdir } from "node:os";
import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { describe, expect, it } from "vitest";
import { deterministic } from "./DeterministicProvider.ts";
import type { Dialect } from "./GenerateRequest.ts";

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = join(here, "../../..");
const crateRoot = join(tmpdir(), "datasources-rust-generated-compile");
const targetDir = join(crateRoot, "target");
const datasourcesPath = join(repoRoot, "rust/datasources").replaceAll("\\", "/");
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
    `[package]\nname = "generated_compile"\nversion = "0.0.0"\nedition = "2021"\npublish = false\n\n[dependencies]\ndatasources = { path = "${datasourcesPath}" }\nfutures-util = { version = "0.3", default-features = false, features = ["std"] }\n\n[lints.rust]\nwarnings = "deny"\n`,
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

const cargoCheck = (crateDir: string): void => {
  const result = spawnSync("cargo", ["check"], {
    cwd: crateDir,
    encoding: "utf8",
    env: { ...process.env, CARGO_TARGET_DIR: targetDir },
  });
  if (result.status !== 0) {
    throw new Error(result.stderr || result.stdout || `cargo check exited ${result.status}`);
  }
};

const generateCrate = async (
  files: Record<string, string>,
  settings: Record<string, string> = {},
  typesOnly = false,
): Promise<{ texts: Record<string, string>; crateDir: string }> => {
  const crateDir = join(crateRoot, `${process.hrtime.bigint()}`);
  const request = requestOf(files, settings);
  const types = await deterministic.generateTypes(request);
  const repos = typesOnly ? [] : await deterministic.generateRepositories(request);
  const texts = writeCrate(crateDir, [...types, ...repos], typesOnly);
  cargoCheck(crateDir);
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

describe("generated rust compiles", () => {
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

  it("two-argument update and delete compile when ICRUDRepository is in scope", async () => {
    const { texts, crateDir } = await generateCrate(yaml(entity("contact", idName())));
    expect(textOf(texts, "contactsRepository.rs")).toContain(
      "pub async fn update(&self, item: Contact, by_where: Option<&dyn IWhere>) -> Result<Response>",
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
    cargoCheck(crateDir);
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
    expect(textOf(texts, "contactsRepository.rs")).toContain("async fn read_single_where");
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
    expect(textOf(texts, "mod.rs")).toContain("pub mod contacts_repository;");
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

  it("compiles a service bound to an already-plural type name", async () => {
    const files = {
      ...yaml(
        entity(
          "game_reviews",
          `${idName()}\n${field("game_id", "type: biginteger")}`,
        ),
      ),
      "services.yaml": `version: 1.0.0
services:
  - game_reviews:
      tags: [crud_service]
      types: [game_reviews]
      methods:
        - get_by_game_id:
            input: biginteger
            output: game_reviews[]
`,
    };
    const crateDir = join(crateRoot, `${process.hrtime.bigint()}`);
    const request = requestOf(files);
    const types = await deterministic.generateTypes(request);
    const repos = await deterministic.generateRepositories(request);
    const services = await deterministic.generateServices(request);
    const texts = writeCrate(crateDir, [...types, ...repos, ...services], false);
    expect(textOf(texts, "gameReview.rs")).toContain("pub struct GameReview");
    expect(textOf(texts, "gameReviewsService.rs")).toContain("use super::super::GameReview;");
    expect(textOf(texts, "gameReviewsService.rs")).not.toContain("use super::super::GameReviews;");
    cargoCheck(crateDir);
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

  it("REST contacts", async () => {
    const texts = await generate(restFiles(), { "languages.typescript.casing.fields": "camel" });
    expect(textOf(texts, "contactsRepository.rs")).toContain(
      "Ok(Self { inner: Arc::new(repo), address, phone, contact_settings, contact_preferences, contact_source })",
    );
    expect(textOf(texts, "repositoryRegistry.rs")).toContain("fn contacts(");
  });

  it("QS contacts", async () => {
    const texts = await generate(qsFiles());
    expect(textOf(texts, "repositoryRegistry.rs")).toContain("fn contacts(");
    expect(textOf(texts, "contactsRepository.rs")).toMatch(/Ok\(Self \{ inner: Arc::new\(repo\), /);
  });
});
