# Command Line (CLI)

`@deterministic-code/datasources-cli` installs provider packages and writes a local `.env`. {{Datasource.Default|Datasource.default|default()}} reads `INSTALLED_PROVIDERS`, `PROVIDER`, and `DATASOURCE_URL`. Process env overrides the same keys in `.env`. Missing `PROVIDER` throws.

```sh
npx @deterministic-code/datasources-cli setup
npx @deterministic-code/datasources-cli add sqlite
npx @deterministic-code/datasources-cli remove sqlite
npx @deterministic-code/datasources-cli generate all --dialect typescript
npx @deterministic-code/datasources-cli migrations create
npx @deterministic-code/datasources-cli hooks install
```

Pass `--languages ts|rust|csharp` when the directory has more than one project type, or to install more than one language in one call. From this repo: `npm run setup` or `npm run cli -- add sqlite`.

## Setup

Interactive `.env` and datasource install. `--datasources` names the engines to install for `--languages`. A confirm writes `deterministic/types.yaml` (a starter `item` type) and an empty `deterministic/datasource.yaml` when that directory is missing. `--yes` skips prompts and uses those names, or defaults / existing `.env` when none are given; it does not scaffold the spec. When a requested language has no project (`package.json`, `Cargo.toml`, or `.csproj`/`.sln`), setup, add, and remove stop with a message and do not install packages. Setup also writes the generated-registry hook for each language (see Generate). Interactive setup asks `Install the block-generated hook? (Y/n)`. `--yes` installs it. `--dry-run` prints the paths and writes nothing. The datasources repo itself is skipped. Checked SQL dialects (`sqlite`, `postgres`, `mysql`, `sqlserver`, `oracle`) install `@deterministic-code/migraters` and run `migrate-init --language <typescript|csharp|rust>` with those dialects. `ts` maps to `typescript`. `add` and `remove` re-run init with the same languages and the remaining SQL dialects.

```sh
npx @deterministic-code/datasources-cli setup
npx @deterministic-code/datasources-cli setup --yes
npx @deterministic-code/datasources-cli setup --yes --languages csharp rust --datasources sqlite postgres
```

| Flag | Meaning |
| --- | --- |
| `--cwd <dir>` | Consumer project directory (default: `.`) |
| `--languages ts\|rust\|csharp` | Project languages (default: every type found) |
| `--datasources <name...>` | Datasources to install (default: existing `.env`) |
| `--dry-run` | Print package-manager commands without running them |
| `--yes` | Setup without prompts |
| `--local` | Dev only. Install from this datasources checkout (`file:`, `--path`, project reference). Walks from `--cwd` to find `typescript/datasources`. Sample e2e: `npx setup --yes` is published packages; `npx setup --yes --local` is this repo. |

## Add

Add datasource packages. Updates `.env` `INSTALLED_PROVIDERS` when a `.env` already exists.

```sh
npx @deterministic-code/datasources-cli add sqlite postgres
```

| Flag | Meaning |
| --- | --- |
| `--cwd <dir>` | Consumer project directory (default: `.`) |
| `--languages ts\|rust\|csharp` | Project languages (default: every type found) |
| `--datasources <name...>` | Datasources to add |
| `--dry-run` | Print package-manager commands without running them |

## Remove

Remove datasource packages and drop them from `.env`.

```sh
npx @deterministic-code/datasources-cli remove postgres
```

| Flag | Meaning |
| --- | --- |
| `--cwd <dir>` | Consumer project directory (default: `.`) |
| `--languages ts\|rust\|csharp` | Project languages (default: every type found) |
| `--datasources <name...>` | Datasources to remove |
| `--dry-run` | Print package-manager commands without running them |

## Version

`version` snapshots YAML in the deterministic project. A project whose `types.yaml` has `file:` includes, and that has no legacy `version-*` directories, writes one chain per module under `deterministic/versions/<module>/version-<stamp>-<seq>/diff.yaml`. The module name is the included file stem (`identity.yaml` → `identity`, `identity/types.yaml` → `identity`). A module may keep the flat files `<module>.yaml`, `<module>_datasource.yaml`, `<module>_datasource_seeds.yaml`, and `<module>_services.yaml`, or the folder `<module>/` with `types.yaml`, `datasource.yaml`, `datasource_seeds.yaml`, and `services.yaml`. Root files (`types.yaml`, `datasource.yaml`, `settings.yaml`, `services.yaml`, `datasource_seeds.yaml`) form the `root` module. `includes: - file:` resolves relative to the including file. `version` with no module names snapshots every module in dependency order. `version identity` snapshots that module, then every module that depends on it (reverse of `dependsOn`), and writes a diff for each whose files differ from their last snapshot. `--dry-run` prints each path or `<module>: unchanged`. When every selected module is unchanged, the command prints `unchanged`. If a file still differs after snapshotting, the command prints the file and module and does not print `unchanged`. `generate all` uses the same comparison.

A project that already has a flat `deterministic/version-*` chain keeps that layout. `generate all` then writes `0001_up.sql`, `0002_up.sql`, and so on.

Each `diff.yaml` is a mapping of file name to a delta. A new file is `{ added: true, content: <document> }`. A removed file is `{ removed: true }`. A path change with the same document is `{ moved_from: <old path> }`. A keyed list (`types`, `seeds`) records `added`, `changed`, and `removed`. Other mappings record nested field deltas.

`settings.yaml` may set `modules.<name>.depends_on` and `modules.<name>.files` when the stem rules are not enough. Generate orders modules so a foreign-key target is created first. A cycle is an error that names the cycle.

```sh
npx @deterministic-code/datasources-cli version
npx @deterministic-code/datasources-cli version identity applications
npx @deterministic-code/datasources-cli version --dry-run
```

| Flag | Meaning |
| --- | --- |
| `--cwd <dir>` | Consumer project directory (default: `.`) |
| `--input <dir>` | Deterministic project (default: `./deterministic`) |
| `--dry-run` | Print the version path without writing |

## Generate

`generate` reads a deterministic project and writes one language dialect. The word after `generate` is `all`, `types`, `schema`, `repositories`, `services`, or `datasource`. `--dialect` is `csharp`, `typescript`, or `rust`. SQL dialects come from `settings.yaml` (`backend.datasources`, default `sqlite`).

```sh
npx @deterministic-code/datasources-cli generate all --dialect typescript --input ./deterministic --output ./generated
npx @deterministic-code/datasources-cli generate schema --dialect rust
npx @deterministic-code/datasources-cli generate repositories --dialect csharp
npx @deterministic-code/datasources-cli generate services --dialect csharp
```

| Flag | Meaning |
| --- | --- |
| `--dialect csharp\|typescript\|rust` | Language of the generated types and repositories |
| `--provider <name>` | Spec provider (default: `deterministic`) |
| `--input <dir>` | Deterministic project (default: `./deterministic`) |
| `--output <dir>` | Generated files (default: `./generated`) |
| `--no-migrations` | Skip SQL migrations. `generate all` writes them by default |
| `--no-auto-migrate-up` | Skip migrate-up. `generate all` applies them by default |
| `--delete` | Remove files in `--output` that this generate did not write (default: off) |
| `--migrations-root <dir>` | Writes `<root>/<dialect>/migrations/` on `generate all` (default: `sql`) |
| `--stored-procedures` | Emit stored-procedure migrations when the dialect can. `settings.yaml` `datasource.use_stored_procedures: true` has the same effect |
| `--pluralize-table-names` | Plural table names in SQL and runtime queries (default). Procedure names stay plural |
| `--no-pluralize-table-names` | Singular table names. Procedure names stay plural |
| `--table-names Pascal\|Camel\|Snake\|Kebab\|Auto` | Casing for generated SQL table names (`Auto` is Snake) |
| `--column-names Pascal\|Camel\|Snake\|Kebab\|Auto` | Casing for generated SQL column names (`Auto` is Snake) |
| `--object-names Upper\|Lower\|Auto` | Letter case for SQL object names after table-name casing. Columns stay on `--column-names` (`Auto` preserves) |
| `--sql-keywords Upper\|Lower\|Auto` | Letter case for SQL keywords and native types (`Auto` is Upper) |
| `--batch-separator <text>` | Whole-line SQL batch separator (`settings.yaml` `datasource.batch_separator`, default `GO`) |
| `--file-names Pascal\|Camel\|Snake\|Kebab\|Auto` | Casing for generated language file names |
| `--type-names Pascal\|Camel\|Snake\|Kebab\|Auto` | Casing for generated type identifiers (`--types` is the same flag) |
| `--field-names Pascal\|Camel\|Snake\|Kebab\|Auto` | Casing for generated fields (`--fields` is the same flag) |
| `--folder-names Pascal\|Camel\|Snake\|Kebab\|Auto` | Casing for generated folders (`--directories` is the same flag) |

`generate all` writes SQL migrations into the [migraters](https://github.com/deterministic-code/migraters) layout and runs migrate-up. The connection is `PROVIDER` and `DATASOURCE_URL` from `.env`. Process env overrides the file. An in-memory `DATASOURCE_URL` skips migrate-up. `--dry-run` prints the migrate-up command and leaves the migration files unwritten. `--stored-procedures` and `settings.yaml` `datasource.use_stored_procedures: true` both turn on stored-procedure migrations.

When `datasource.yaml` is omitted, generate includes every `datasource_type` and `view_type`. Table and column names use the default mapping: a plural snake table and snake columns, unless `--no-pluralize-table-names` or `datasource.pluralize_datatable_names: false`. An explicit `datasource.yaml` still wins. SQL table/column/object/keyword flags overlay `datasource.casing.*` and do not change `--type-names` / `--field-names`.

`types` writes datasource and view types under `<output>/types/{datasource|view}/generated/`. `schema` writes one `Schema` map per repository entity under `<output>/schemas/`. `repositories` writes one repository class per datasource table under `<output>/repositories/` and assigns that schema. `services` writes a CRUD service class per `services.yaml` `crud_service` under `<output>/services/`. `datasource` writes SQL under `<output>/sql/`. `all` writes types, schema, repositories, and services under `<output>`, and SQL only under `--migrations-root`.

`generate` writes types, schema, repositories, and services under `--output` (default `./generated`). The app imports that registry. C# `RepositoryRegistry` uses `[ModuleInitializer]`. TypeScript imports the generated `repositoryRegistry`. Rust generate writes `src/generated.rs` so the crate can `mod generated;` and `use generated::…`. Generate does not rewrite `Cargo.toml`, `.csproj`, or `main`.

Rust wrappers generated before CLI 0.1.89 must be regenerated before crate 0.1.87 (and later crates that require `create_row` / `update_row` / `delete_row`). Those wrappers did not forward row writes, so dictionary children received zero `uuid` / `created` / `version` instead of database defaults.

## Migrations

`generate all` writes these files and runs migrate-up. `migrations create` writes the same SQL and leaves the database unchanged. Dialects come from `settings.yaml` (`backend.datasources`, default `sqlite`). Without version diffs, the files are `0001_initial_up.sql` and `0001_initial_down.sql`. A legacy flat chain writes `0001_up.sql`, `0002_up.sql`, and so on. Per-module chains write `NNNN_<module>_initial_{up,down}.sql` and later `NNNN_<module>_<seq>_up.sql`. `NNNN` is a global position. Generate never renames an existing migration file; a new module version takes the next free number. Two branches that add migrations can collide on `NNNN`; resolve that as a normal numbered-file merge.

A pair under `deterministic/custom/<dialect>/` named `<order>_<name>_<up|down>.sql` is copied into the migrations directory as `<order>_up_custom_<order>_<name>_<up|down>.sql`. `order` is 1–999. Order N runs after generated migration N (`0001_initial`, `000N_up`, `000N_stored_procedures`) and before N+1, so a seed can use `0001` when the schema is `0001_initial`. `npx --yes --package @deterministic-code/migraters migrate-create --provider sqlite --name add_notes` scaffolds an empty pair in that directory.

```sh
npx @deterministic-code/datasources-cli migrations create
npx @deterministic-code/datasources-cli migrations create --input ./deterministic --migrations-root sql
```

| Flag | Meaning |
| --- | --- |
| `--provider <name>` | Spec provider (default: `deterministic`) |
| `--input <dir>` | Deterministic project (default: `./deterministic`) |
| `--migrations-root <dir>` | Writes `<root>/<dialect>/migrations/` (default: `sql`) |
| `--stored-procedures` | Emit stored-procedure migrations when the dialect can. `settings.yaml` `datasource.use_stored_procedures: true` has the same effect |
| `--pluralize-table-names` | Plural table names in SQL (default). Procedure names stay plural |
| `--no-pluralize-table-names` | Singular table names. Procedure names stay plural |
| `--table-names Pascal\|Camel\|Snake\|Kebab\|Auto` | Casing for generated SQL table names (`Auto` is Snake) |
| `--column-names Pascal\|Camel\|Snake\|Kebab\|Auto` | Casing for generated SQL column names (`Auto` is Snake) |
| `--object-names Upper\|Lower\|Auto` | Letter case for SQL object names after table-name casing (`Auto` preserves) |
| `--sql-keywords Upper\|Lower\|Auto` | Letter case for SQL keywords and native types (`Auto` is Upper) |
| `--batch-separator <text>` | Whole-line SQL batch separator (`settings.yaml` `datasource.batch_separator`, default `GO`) |

Re-running overwrites the same files.

Apply and roll back with migraters. `setup` / `add` installs `@deterministic-code/migraters` and runs `migrate-init --language` for each language and its SQL dialects. `--migrations-root` defaults to `sql`, matching `migrations create`. Omit `--connection` when the dialect env var is set (`SQLITE_PATH` for sqlite). `migrate-down` rolls back one migration and requires the token it prints, passed as `--confirm`.

```sh
npx --yes --package @deterministic-code/migraters migrate-up --provider sqlite --connection ./app.sqlite
npx --yes --package @deterministic-code/migraters migrate-down --provider sqlite --connection ./app.sqlite --confirm TOKEN
```

## Hooks

`hooks install` copies `block-generated.mjs` into the project and merges registrations into `.cursor/hooks.json` and `.claude/settings.json`. Existing hooks stay. A second run writes nothing when the entries are already present. `--host claude|cursor|all` selects which configs to write. With no `--host`, the command uses whichever of `.claude/` and `.cursor/` already has a settings file, or both when neither exists.

The hook denies agent writes under a directory named `generated`, Rust `src/generated.rs`, SQL under a `migrations` directory, `version-*/diff.yaml`, and the hook files themselves. `datasources-cli generate`, `version`, `hooks`, and reads stay allowed. Hand-written SQL stays under `deterministic/custom/<dialect>/`.

```sh
npx @deterministic-code/datasources-cli hooks install
npx @deterministic-code/datasources-cli hooks install --host claude
npx @deterministic-code/datasources-cli hooks install --dry-run
```

| Flag | Meaning |
| --- | --- |
| `--cwd <dir>` | Consumer project directory (default: `.`) |
| `--yes` | Install without prompts |
| `--dry-run` | Print paths without writing |
| `--host claude\|cursor\|all` | Host configs to write (default: detected) |

## .env

`setup` writes these keys. `add` / `remove` update the provider list. Other keys already in the file are kept. Process env overrides the same three keys. {{Create|create|create}} with omitted options registers each name in `INSTALLED_PROVIDERS` and the provider inferred from `DATASOURCE_URL`. The datasource itself is `PROVIDER`.

| Key | Default | Meaning |
| --- | --- | --- |
| `INSTALLED_PROVIDERS` | scheme of `DATASOURCE_URL` | Comma-separated providers `Create` registers. |
| `PROVIDER` | | Datasource `Create` returns. |
| `DATASOURCE_URL` | `sqlite:///:memory:` | Connection URL. Schema is the `schema` query. |

```sh
INSTALLED_PROVIDERS=sqlite,postgres
PROVIDER=postgres
DATASOURCE_URL=postgres://localhost/db?schema=public
```

SQLAlchemy-style SQLite URLs: `sqlite:///:memory:`, `sqlite:///app.db`, `sqlite:////tmp/app.db`.
