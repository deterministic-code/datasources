---
name: datasources
description: >-
  Uses Datasources across C#, Rust, and TypeScript: install packages, run setup
  and add providers, generate repositories from types.yaml and datasource.yaml,
  write services.yaml and generate CRUD services, write datasource_seeds.yaml,
  write mappers and type converters, run commands and readers, build
  repositories, call AddEnriched and AddLinked, and write Where and other
  statements from the documented examples. Use when the user mentions
  datasources, repository generation, types.yaml, datasource.yaml, services.yaml,
  crud_service, datasource_seeds, mapper, type converter, command, reader,
  AddEnriched, AddLinked, Where, SelectStatement, a read method that joins
  tables, tree, graph, view_type, or category_tree.
---

<!-- Generated from docs/. Edit the markdown in docs/ and run npm run docs:skill. -->

# Datasources

C# is the reference. Rust and TypeScript match its call shape (`Read` / `read` / `read`).

Read one file below. Do not load the rest.

## Rules

- A select names PascalCase entity types and properties (`Contact.FirstName`), not table or column names.
- Read is convert, then map. Do not fold mapping into the converter.
- When writing code, find the closest row in [examples.md](skills/examples.md), open that language's snippet, and use the same objects the sample uses (connection, repository, enrichment). Include every type the sample defines.
- `AddEnriched` is a read fill. A `List` on a CRUD repository is also written with the parent. `AddLinked` reads the related repository and writes the association through the link repository. Register a child repository's own fills on that child, then register the child on the parent. Read [enrichment.md](skills/enrichment.md) before either call.
- Types, repositories, SQL, seed rows, and CRUD services come from `types.yaml`, `datasource.yaml` when it exists, `datasource_seeds.yaml` when it exists, and `services.yaml` when it exists. After you change any of those files, run `npx @deterministic-code/datasources-cli version`, then `npx @deterministic-code/datasources-cli generate all --dialect csharp|typescript|rust`. `version` writes the next `versions/<module>/version-*/diff.yaml`, or the next flat `version-*/diff.yaml` when that legacy chain already exists. When it prints `unchanged`, stop. Seed row keys, field names, and which `idN` values the next migration inserts are in generation.md. How to write `services.yaml` is in crud-service-methods.md.
- Do not create, edit, or delete generator output (a directory named `generated`, Rust `src/generated.rs`, SQL under a `migrations` directory, or `version-*/diff.yaml`). If `generate all` fails, stop immediately. Report the command's error unchanged. Do not patch generated code. Change `types.yaml`, `datasource.yaml`, `datasource_seeds.yaml`, or `services.yaml` and run `version`, then `generate all` again. On the first turn that uses this skill, before opening other topic files, check whether the block-generated hook is registered in `.claude/settings.json` or `.cursor/hooks.json`. If it is missing, offer to run `npx @deterministic-code/datasources-cli hooks install` and wait for a yes. generation.md lists the files to write. Skip that offer when the project root contains `scripts/generate-skill.mjs`.
- A read that joins tables, or one endpoint in place of several calls, is one SelectStatement with joins. Fold the flat rows with NestedToObjectEnrichmentStrategy in TypeScript and C#. Do not group those rows by hand. The recipe is in select-statement.md.
- A nested children list on a self-parent is a `tree` `view_type`. Nested edges through a self-junction is a `graph` `view_type`. Author those types in tree-graph.md. Do not hand-write TreeReadonlyEnrichmentStrategy or GraphReadonlyEnrichmentStrategy.

## Install and setup

Install the core package for the project language.

```sh
npm install @deterministic-code/datasources
dotnet add package Datasources
cargo add datasources
```

Then install dialects and write `.env`:

```sh
npx @deterministic-code/datasources-cli setup --yes --languages ts|rust|csharp --datasources sqlite postgres
```

`--languages` is the project language. `--datasources` is the engine (`sqlite`, `postgres`, `mysql`, `sqlserver`, `oracle`, and the other catalog names). `add` installs more engines later. Checked SQL dialects also install `@deterministic-code/migraters` and run `migrate-init`. Run `setup` without `--yes` for prompts. Provider package names are in [downloading.md](skills/downloading.md). Flags and `.env` are in [setup.md](skills/setup.md).

## Open one file

| Task | File |
| --- | --- |
| Install packages | [downloading.md](skills/downloading.md) |
| setup / add / remove / .env | [setup.md](skills/setup.md) |
| Generate from types.yaml and datasource.yaml | [generation.md](skills/generation.md) |
| Write services.yaml / generate services | [crud-service-methods.md](skills/crud-service-methods.md) |
| Tree / graph view types | [tree-graph.md](skills/tree-graph.md) |
| Seed rows in datasource_seeds.yaml | [generation.md](skills/generation.md) |
| Mappers and the read pipeline | [mappings.md](skills/mappings.md) |
| Type converters | [type-converters.md](skills/type-converters.md) |
| Command | [command.md](skills/command.md) |
| Reader | [reader.md](skills/reader.md) |
| Repositories overview | [repositories.md](skills/repositories.md) |
| ReadonlyRepository | [readonly-repository.md](skills/readonly-repository.md) |
| CRUDRepository | [crud-repository.md](skills/crud-repository.md) |
| BulkRepository | [bulk-repository.md](skills/bulk-repository.md) |
| Repository factories | [repository-factories.md](skills/repository-factories.md) |
| AddEnriched / AddLinked | [enrichment.md](skills/enrichment.md) |
| Statements | [statements.md](skills/statements.md) |
| Where | [where.md](skills/where.md) |
| Expressions | [expressions.md](skills/expressions.md) |
| SelectStatement | [select-statement.md](skills/select-statement.md) |
| InsertStatement | [insert-statement.md](skills/insert-statement.md) |
| UpdateStatement | [update-statement.md](skills/update-statement.md) |
| DeleteStatement | [delete-statement.md](skills/delete-statement.md) |
| Other statements | [other-statements.md](skills/other-statements.md) |
| Example index | [examples.md](skills/examples.md) |
