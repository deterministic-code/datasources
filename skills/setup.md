<!-- Generated from docs/. Edit the markdown in docs/ and run npm run docs:skill. -->

# Command Line (CLI)

`@deterministic-code/datasources-cli` installs provider packages and writes a local `.env`. `Datasource.Default` / `Datasource.default` / `default()` reads `INSTALLED_PROVIDERS`, `PROVIDER`, and `DATASOURCE_URL`. Process env overrides the same keys in `.env`. Missing `PROVIDER` throws.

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

`setup` writes these keys. `add` / `remove` update the provider list. Other keys already in the file are kept. Process env overrides the same three keys. `Create` / `create` / `create` with omitted options registers each name in `INSTALLED_PROVIDERS` and the provider inferred from `DATASOURCE_URL`. The datasource itself is `PROVIDER`.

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
