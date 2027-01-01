<!-- Generated from docs/. Edit the markdown in docs/ and run npm run docs:skill. -->

# Repository generation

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

## Repository Generation

`generate all` reads a Types Specification and writes the types, the schema maps, the repositories, CRUD services from `services.yaml`, and SQL for one language. `setup` and `generate` wire the generated registry so `Datasource.Default` / `Datasource.default` / `default()` binds each plural name.

See [Generate](#generate) for flags and output paths. A `services.yaml` `crud_service` names methods with the [CRUD service methods](crud-service-methods.md) grammar.

### User

A Types Specification is the `deterministic` directory. `types.yaml` lists each entity. Tag a type `datasource_type` when it is a table.

```yaml
version: 1.0.0
types:
  - user:
      tags:
        - datasource_type
      fields:
        - id:
            type: integer
            is_id: true
        - username:
            type: string
            size: 128
        - is_enabled:
            type: boolean
```

`generate all` writes the `User` type, the `Users` / `users` / `users()` repository, and SQL.

Rust wrappers generated before CLI 0.1.89 must be regenerated when moving to crate 0.1.87. The older wrappers omit `create_row` / `update_row` / `delete_row`, so child inserts fill `uuid`, `created`, and `version` with type zeros instead of leaving those columns to the database.

Author `readonly_lookup` and `cache_lookup` as `options` on the matching type in `datasource.yaml` (a list of single-key boolean maps). Unknown option names fail generate. `readonly_lookup: true` makes the generated repository read-only. Create, update, and delete stay off that class. Rows for a `datasource_type` with that option come from `datasource_seeds.yaml`, not from repository writes. `cache_lookup: true` compiles those seed rows into the generated repository: `Read` / `read` / `read` and `ReadSingle` / `readSingle` / `read_single` return that list and do not open a command. Those generated `Read` / `read` / `read` methods are the only lookup path; enrichment uses them. Rust's `*_row_repository` for that type returns the generated repository, so a row enrichment of it uses that cache and does not query the table. Parameterless or empty query returns every cached row; a `Where` / `where` / `where` filters the list in memory. `cache_lookup` requires `readonly_lookup: true` and seed rows for that type. `created` / DateAdded and `version` are set on a cached object only when that seed row has those keys. A `readonly_lookup` tag on the type is the same as the option.

```yaml
# types.yaml
- gender:
    tags: [datasource_type]
    fields:
      - id:
          type: integer
          is_id: true
      - name:
          type: string
```

```yaml
# datasource.yaml
- gender:
    options:
      - readonly_lookup: true
      - cache_lookup: true
```

A `view_type` that does not inherit a base type (`inherits` is missing, or is `dictionary`) is not a table. Generate emits no SQL for it. A dictionary view always gets a type in `types/view/`. Generate emits a repository for an unused dictionary only when `key.references` names a table; without those references, generate emits the view type only. A host field `settings: game_settings_map{}` stays enrichment on the host repository. A view that inherits a datasource type overlays that parent table.

#### Ignore

Optional `ignore.yaml` lists types that generate skips. Missing the file leaves output unchanged. `datasources-cli version` does not snapshot it.

```yaml
ignore-types:
  - application: [all]
  - uri: services
```

Each entry is a type name (a `datasource_type`, or a `view_type` bound to one) and what to skip: one value or a list. Ignoring a table applies the same values to view types that inherit it.

| Value | Not generated |
| --- | --- |
| `types` | the type struct/class |
| `schema` | the generated `Schema` map |
| `repositories` | the repository and its registry entry, including tree, graph, and dictionary repositories over it; its services; its schema |
| `services` | `crud_service` entries bound to it |
| `datasource` | its table, indexes, and seed rows in the SQL migrations |
| `all` | all of the above |

An unknown type or value, or a malformed file, fails generate. `types` without `repositories` for the same name fails. `schema` without `repositories` for the same name fails. Ignoring `repositories` also ignores `schema`. A kept type must not have a field of an ignored type, a kept repository must not embed a skipped repository, and a kept table must not have a foreign key to a skipped table. Those errors name both sides. A parent and child that are both ignored succeed.

`services.yaml` stays whole. A `crud_service` bound to an ignored type is skipped and logged.

`datasource` does not emit `DROP` for an ignored table. An existing database keeps the table. A new database does not get it. Un-ignoring a type does not write a version diff; generate then includes the historical `CREATE` again.

##### C#

```csharp
npx @deterministic-code/datasources-cli generate all --dialect csharp
```

##### Rust

```rust
npx @deterministic-code/datasources-cli generate all --dialect rust
```

##### TypeScript

```typescript
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

`generate all` writes the SQL migrations and runs migrate-up against `DATASOURCE_URL`. `--no-migrations` skips the files. `--no-auto-migrate-up` skips applying them. See [Migrations](#migrations) to write, apply, or roll back a migration on its own.

`Create` / `create` / `create` returns that entity. `ReadSingle` / `readSingle` / `read_single` returns the same entity. `Update` and `Delete` return `Response`.

##### C#

```csharp
using Backend.Types.Datasource;

dynamic ds = Datasource.Default;

User created = await ds.Users.Create(new User { Username = "ada", IsEnabled = true });
User? loaded = await ds.Users.ReadSingle();
created.Username = "ada-v2";
Response updated = await ds.Users.Update(created);
Response deleted = await ds.Users.Delete(created);
```

##### Rust

```rust
use datasources::{default, Response, Row, Value};

let ds = default()?;
let users = ds.as_ref().users();
let mut created = Row::new();
created.insert("username".into(), Value::from("ada"));
created.insert("is_enabled".into(), Value::from(true));
let mut created = users.create(&mut created).await?;
let loaded = users.read_single(None, None, None).await?;
created.insert("username".into(), Value::from("ada-v2"));
let updated: Response = users.update(&created, None).await?;
let deleted: Response = users.delete(&created, None).await?;
```

##### TypeScript

```typescript
import { Datasource } from "@deterministic-code/datasources";

const ds = Datasource.default;

const created = await ds.users.create({ id: 0, username: "ada", isEnabled: true });
const loaded = await ds.users.readSingle();
created.username = "ada-v2";
const updated = await ds.users.update(created);
const deleted = await ds.users.delete(created);
```

### Users and roles

The same `user` table, plus `role` and a `user_role` junction tagged `many_to_many`. A `roles` list on `user` that references `user_role.user_id` generates a linked enrichment: `AddLinked` / `addLinked` / `add_linked`.

```yaml
version: 1.0.0
types:
  - user:
      tags:
        - datasource_type
      fields:
        - id:
            type: integer
            is_id: true
        - username:
            type: string
            size: 128
        - is_enabled:
            type: boolean
        - roles:
            type: role[]
            references: user_role.user_id
  - role:
      tags:
        - datasource_type
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
            size: 64
  - user_role:
      tags:
        - datasource_type
        - many_to_many
      fields:
        - user_id:
            references: user.id
        - role_id:
            references: role.id
```

##### C#

```csharp
npx @deterministic-code/datasources-cli generate all --dialect csharp
```

##### Rust

```rust
npx @deterministic-code/datasources-cli generate all --dialect rust
```

##### TypeScript

```typescript
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

`generate all` writes the SQL migrations and runs migrate-up against `DATASOURCE_URL`. `--no-migrations` skips the files. `--no-auto-migrate-up` skips applying them. See [Migrations](#migrations) to write, apply, or roll back a migration on its own.

Create a role, then a user that lists that role. `Create` / `create` / `create` writes the junction row. `ReadSingle` / `readSingle` / `read_single` fills `Roles` / `roles` / `roles`. Delete removes the user and the junction; the role row stays.

##### C#

```csharp
using Backend.Types.Datasource;

dynamic ds = Datasource.Default;

Role admin = await ds.Roles.Create(new Role { Name = "admin" });
User created = await ds.Users.Create(new User
{
    Username = "ada",
    IsEnabled = true,
    Roles = [admin],
});
User? loaded = await ds.Users.ReadSingle();
Response deleted = await ds.Users.Delete(created);
```

##### Rust

```rust
use datasources::{default, encode_rows, Response, Row, Value};

let ds = default()?;
let roles = ds.as_ref().roles();
let mut admin = Row::new();
admin.insert("name".into(), Value::from("admin"));
let admin = roles.create(&mut admin).await?;
let users = ds.as_ref().users();
let mut created = Row::new();
created.insert("username".into(), Value::from("ada"));
created.insert("is_enabled".into(), Value::from(true));
created.insert("roles".into(), encode_rows(&[admin]));
let created = users.create(&mut created).await?;
let loaded = users.read_single(None, None, None).await?;
let deleted: Response = users.delete(&created, None).await?;
```

##### TypeScript

```typescript
import { Datasource } from "@deterministic-code/datasources";

const ds = Datasource.default;

const admin = await ds.roles.create({ id: 0, name: "admin" });
const created = await ds.users.create({
  id: 0,
  username: "ada",
  isEnabled: true,
  roles: [admin],
});
const loaded = await ds.users.readSingle();
const deleted = await ds.users.delete(created);
```

### Legacy tables

When `datasource.yaml` is omitted, generate maps a plural snake table and snake columns. An explicit `datasource.yaml` still wins. `mapping` on a type is the stored table. `mapping` on a field is the stored column. `is_unique` writes a unique index.

The type stays `user`. The stored table is `OldUsersTbl`. `Username` is unique and stored as `LoginNm`.

```yaml
version: 1.0.0
types:
  - user:
      tags:
        - datasource_type
      fields:
        - id:
            type: integer
            is_id: true
        - username:
            type: string
            size: 128
        - is_enabled:
            type: boolean
```

```yaml
version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types:
  - user:
      mapping: OldUsersTbl
      fields:
        - id:
            mapping: UsrID
        - username:
            is_unique: true
            mapping: LoginNm
        - is_enabled:
            mapping: ActvFlg
```

##### C#

```csharp
npx @deterministic-code/datasources-cli generate all --dialect csharp
```

##### Rust

```rust
npx @deterministic-code/datasources-cli generate all --dialect rust
```

##### TypeScript

```typescript
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

`generate all` writes the SQL migrations and runs migrate-up against `DATASOURCE_URL`. `--no-migrations` skips the files. `--no-auto-migrate-up` skips applying them. See [Migrations](#migrations) to write, apply, or roll back a migration on its own.

The generated repository maps those stored names. The CRUD call still uses `Username` / `username` / `username`.

##### C#

```csharp
using Backend.Types.Datasource;

dynamic ds = Datasource.Default;

User created = await ds.Users.Create(new User { Username = "ada", IsEnabled = true });
User? loaded = await ds.Users.ReadSingle();
created.Username = "ada-v2";
Response updated = await ds.Users.Update(created);
Response deleted = await ds.Users.Delete(created);
```

##### Rust

```rust
use datasources::{default, Response, Row, Value};

let ds = default()?;
let users = ds.as_ref().users();
let mut created = Row::new();
created.insert("username".into(), Value::from("ada"));
created.insert("is_enabled".into(), Value::from(true));
let mut created = users.create(&mut created).await?;
let loaded = users.read_single(None, None, None).await?;
created.insert("username".into(), Value::from("ada-v2"));
let updated: Response = users.update(&created, None).await?;
let deleted: Response = users.delete(&created, None).await?;
```

##### TypeScript

```typescript
import { Datasource } from "@deterministic-code/datasources";

const ds = Datasource.default;

const created = await ds.users.create({ id: 0, username: "ada", isEnabled: true });
const loaded = await ds.users.readSingle();
created.username = "ada-v2";
const updated = await ds.users.update(created);
const deleted = await ds.users.delete(created);
```

### Seeds

Lookup rows live in `datasource_seeds.yaml`, beside `types.yaml` (default `deterministic/datasource_seeds.yaml`). The key under `seeds` is the type name. Each row key is `id` plus a number (`id1`, `id2`). That number is the inserted primary key. The cells are that type's field names. Leave `id` out of the row. A cell is a string, number, boolean, or null.

```yaml
version: 1.0.0
seeds:
  - gender:
      - id1:
          name: Male
      - id2:
          name: Female
```

`includes: - file:` pulls in another seed document. Every included `seeds` list combines with this file (includes first, this document last). There is no `types: { filter }` on seeds.

```yaml
version: 1.0.0
includes:
  - file: genders.yaml
seeds:
  - phone_type:
      - id1:
          name: Mobile
```

`gender` stays the type name when the stored table is `genders`. A mapped column stays the field name here (`email` stored as `email_address` is still `email`). A foreign key is the other row's number (`owner_id: 1` for that type's `id1`). An integer id is that number. A string id is those digits. A uuid id and a field named `uuid` are filled from the type name and the number; leave `uuid` out of the row.

Once any version diff exists, `generate all` reads seed rows from those snapshots. Run `version` after editing the file. The next migration inserts each `idN` that was not in an earlier snapshot of that module. An `idN` already snapshotted stays as inserted: editing its cells or deleting the key leaves the row.

```sh
npx @deterministic-code/datasources-cli version
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

## After the spec changes

After you change `types.yaml`, `datasource.yaml`, `datasource_seeds.yaml`, or `services.yaml`, snapshot the next version, then run `generate all`.

```sh
npx @deterministic-code/datasources-cli version
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

`version` writes `deterministic/versions/<module>/version-<stamp>-<seq>/diff.yaml` when `types.yaml` includes module files and no legacy `version-*` chain exists. Otherwise it writes `deterministic/version-<stamp>-<seq>/diff.yaml` from the top-level YAML, including `datasource_seeds.yaml` and `services.yaml`. `--input` selects the deterministic project (default `./deterministic`). An unchanged spec prints `unchanged` and writes nothing; stop there. `generate all` then reads those snapshots and writes the next migration. Once any version diff exists, seed inserts come from those snapshots, so a seeds edit has to be snapshotted before `generate all`. Pass `--dialect csharp`, `typescript`, or `rust`. Run it once per dialect when the project has more than one. If `generate all` fails, stop immediately. Report the command's error unchanged. Do not patch generated code. Change `types.yaml`, `datasource.yaml`, `datasource_seeds.yaml`, or `services.yaml` and run `generate all` again. CRUD service YAML and `generate services` are in crud-service-methods.md.

## Generated directory hook

Do not create, edit, or delete a directory named `generated`, Rust `src/generated.rs`, SQL under a `migrations` directory, or `version-*/diff.yaml`. The hook replies with `edit types.yaml, datasource.yaml, datasource_seeds.yaml, or services.yaml, run version, then generate all. If generate output is wrong, report a generator bug`.

On the first turn that uses this skill, before opening other topic files, check whether the hook is registered in `.claude/settings.json` or `.cursor/hooks.json`. If it is missing, offer to run `npx @deterministic-code/datasources-cli hooks install` and wait for a yes. Skip the offer when the project root contains `scripts/generate-skill.mjs`. `datasources-cli generate`, `version`, and `hooks` may still write generator output. Hand-written SQL belongs under `deterministic/custom/<dialect>/`.

## Spec tags and dialect files

A tag named `readonly` does nothing. `readonly_lookup: true` on `options` in `datasource.yaml` makes the generated class read-only. A `readonly_lookup` tag on the type is the same flag. A table that is not a readonly lookup still gets a full CRUD class plus `createReadonly()`. Optimistic concurrency is a service concern: `update_by` and `delete_by` enforce a token when a method option `name` is `optimistic_concurrency` and `value` is the token field.

`datasource.sqlite.yaml` replaces `datasource.yaml` for the sqlite generate. It does not merge. Every `mapping` that runtime needs has to be in that file too. A missing one fails with `no such table`.

Run `version`, then `generate all`.
