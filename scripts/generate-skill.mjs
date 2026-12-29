import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { catalog, providers } from "../cli/src/catalog.ts";
import { transformDialects } from "./dialects.mjs";
import { MESSAGE } from "./hooks/block-generated.mjs";
import { parsePointer, slug, snippetFile } from "./sync-examples.mjs";
import { parseToc, uniquePages } from "./toc.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
export const SKILL_ROOTS = ["skills", ".cursor/skills/datasources"];
export const SKILL_REPO = "deterministic-code/datasources";
const BANNER = "<!-- Generated from docs/. Edit the markdown in docs/ and run npm run docs:skill. -->\n\n";
const SKIP_DOCS = new Set(["docs/examples.md", "docs/sections/where-statement.md"]);
const DOC_FENCE = /(^~~~~[\s\S]*?^~~~~)/m;
const CODE_FENCE = /(^```[\s\S]*?^```)/m;

const TOPICS = [
  {
    file: "downloading.md",
    title: "Downloading",
    sources: [{ path: "quickstart.md", sections: ["Installation from source"] }],
    extra: "packages",
  },
  {
    file: "setup.md",
    sources: [{ path: "cli.md", sections: ["Setup", "Add", "Remove", ".env"], intro: true }],
  },
  {
    file: "generation.md",
    title: "Repository generation",
    sources: [
      { path: "cli.md", sections: ["Version", "Generate", "Migrations"] },
      { path: "repository-generation.md", sections: ["User", "Users and roles", "Legacy tables", "Seeds"], intro: true },
    ],
  },
  {
    file: "crud-service-methods.md",
    sources: [{ path: "crud-service-methods.md" }],
  },
  {
    file: "tree-graph.md",
    title: "Tree and graph views",
    sources: [{ path: "repository-generation.md", sections: ["Nested object on a view", "Tree and graph views"] }],
  },
  {
    file: "mappings.md",
    sources: [
      { path: "tutorials/mapping-converting-pipelines.md" },
      { path: "sections/mappers.md" },
      { path: "sections/identity-mapper.md" },
      { path: "sections/dictionary-mapper.md" },
      { path: "sections/pluralizer-mapper.md" },
      { path: "sections/change-casing-mapper.md" },
      { path: "sections/transform-mapper.md" },
      { path: "sections/flat-to-nested-mapper.md" },
    ],
  },
  {
    file: "type-converters.md",
    sources: [{ path: "sections/type-converters.md" }, { path: "sections/metadata-row-type-converter.md" }],
  },
  { file: "command.md", sources: [{ path: "sections/command.md" }, { path: "sections/native.md" }] },
  { file: "reader.md", sources: [{ path: "sections/reader.md" }] },
  { file: "repositories.md", sources: [{ path: "sections/repository.md" }] },
  { file: "readonly-repository.md", sources: [{ path: "sections/readonly-repository.md" }] },
  { file: "crud-repository.md", sources: [{ path: "sections/crud-repository.md" }] },
  { file: "bulk-repository.md", sources: [{ path: "sections/bulk-repository.md" }] },
  { file: "repository-factories.md", sources: [{ path: "sections/repository-factories.md" }] },
  {
    file: "enrichment.md",
    sources: [{ path: "sections/i-enriched.md" }, { path: "sections/enrichment.md" }],
  },
  { file: "statements.md", sources: [{ path: "sections/statements.md" }] },
  { file: "where.md", sources: [{ path: "sections/where-clause.md" }] },
  {
    file: "expressions.md",
    sources: [
      { path: "sections/expressions.md" },
      { path: "sections/expression-evaluator.md" },
    ],
  },
  { file: "select-statement.md", sources: [{ path: "sections/select-statement.md" }] },
  { file: "insert-statement.md", sources: [{ path: "sections/insert-statement.md" }] },
  { file: "update-statement.md", sources: [{ path: "sections/update-statement.md" }] },
  { file: "delete-statement.md", sources: [{ path: "sections/delete-statement.md" }] },
  {
    file: "other-statements.md",
    title: "Other statements",
    sources: [
      { path: "sections/create-table-statement.md" },
      { path: "sections/create-index-statement.md" },
      { path: "sections/execute-stored-procedure-statement.md" },
      { path: "sections/return-statement.md" },
    ],
  },
];

const HASH_ROUTES = [
  { path: "cli.md", hash: "generate", file: "generation.md" },
  { path: "cli.md", hash: "migrations", file: "generation.md" },
  { path: "quickstart.md", hash: "installation-from-source", file: "downloading.md" },
  { path: "repository-generation.md", hash: "tree-and-graph-views", file: "tree-graph.md" },
  { path: "repository-generation.md", hash: "nested-object-on-a-view", file: "tree-graph.md" },
];

// Skill text that is not in docs/. `rules` are always-on bullets on SKILL.md.
// `sections` are markdown appended to a topic file.
export const SKILL_ONLY = {
  rules: [
    "Types, repositories, SQL, seed rows, and CRUD services come from `types.yaml`, `datasource.yaml` when it exists, `datasource_seeds.yaml` when it exists, and `services.yaml` when it exists. After you change any of those files, run `npx @deterministic-code/datasources-cli version`, then `npx @deterministic-code/datasources-cli generate all --dialect csharp|typescript|rust`. `version` writes the next `versions/<module>/version-*/diff.yaml`, or the next flat `version-*/diff.yaml` when that legacy chain already exists. When it prints `unchanged`, stop. Seed row keys, field names, and which `idN` values the next migration inserts are in generation.md. How to write `services.yaml` is in crud-service-methods.md.",
    "Do not create, edit, or delete generator output (a directory named `generated`, Rust `src/generated.rs`, or the SQL migrations `generate all` just wrote). If `generate all` fails, stop immediately. Report the command's error unchanged. Do not patch generated code. Change `types.yaml`, `datasource.yaml`, `datasource_seeds.yaml`, or `services.yaml` and run `generate all` again. In a consumer project, if `.cursor/hooks/block-generated.mjs` is missing, offer to install that hook and wait for a yes. generation.md lists the files to write. Skip that offer when the project root contains `scripts/generate-skill.mjs`.",
    "A read that joins tables, or one endpoint in place of several calls, is one SelectStatement with joins. Fold the flat rows with NestedToObjectEnrichmentStrategy in TypeScript and C#. Do not group those rows by hand. The recipe is in select-statement.md.",
    "A nested children list on a self-parent is a `tree` `view_type`. Nested edges through a self-junction is a `graph` `view_type`. Author those types in tree-graph.md. Do not hand-write TreeReadonlyEnrichmentStrategy or GraphReadonlyEnrichmentStrategy.",
  ],
  sections: {
    "generation.md": `## After the spec changes

After you change \`types.yaml\`, \`datasource.yaml\`, \`datasource_seeds.yaml\`, or \`services.yaml\`, snapshot the next version, then run \`generate all\`.

\`\`\`sh
npx @deterministic-code/datasources-cli version
npx @deterministic-code/datasources-cli generate all --dialect typescript
\`\`\`

\`version\` writes \`deterministic/versions/<module>/version-<stamp>-<seq>/diff.yaml\` when \`types.yaml\` includes module files and no legacy \`version-*\` chain exists. Otherwise it writes \`deterministic/version-<stamp>-<seq>/diff.yaml\` from the top-level YAML, including \`datasource_seeds.yaml\` and \`services.yaml\`. \`--input\` selects the deterministic project (default \`./deterministic\`). An unchanged spec prints \`unchanged\` and writes nothing; stop there. \`generate all\` then reads those snapshots and writes the next migration. Once any version diff exists, seed inserts come from those snapshots, so a seeds edit has to be snapshotted before \`generate all\`. Pass \`--dialect csharp\`, \`typescript\`, or \`rust\`. Run it once per dialect when the project has more than one. If \`generate all\` fails, stop immediately. Report the command's error unchanged. Do not patch generated code. Change \`types.yaml\`, \`datasource.yaml\`, \`datasource_seeds.yaml\`, or \`services.yaml\` and run \`generate all\` again. CRUD service YAML and \`generate services\` are in crud-service-methods.md.

## Generated directory hook

Do not create, edit, or delete a file under a directory named \`generated\`. The hook replies with \`${MESSAGE}\`.

In a consumer project, if \`.cursor/hooks/block-generated.mjs\` is missing, offer to install the hook before editing and wait for a yes. Skip the offer when the project root contains \`scripts/generate-skill.mjs\`.

Copy \`hooks/block-generated.mjs\` from the same directory as this file to \`.cursor/hooks/block-generated.mjs\`. \`datasources-cli generate\` and \`npm run cli\` may still write there. Merge the entries below and keep every hook the project already has. Add a command only when that command is not already listed.

\`.cursor/hooks.json\`:

\`\`\`json
{
  "version": 1,
  "hooks": {
    "preToolUse": [
      { "command": "node .cursor/hooks/block-generated.mjs", "failClosed": true }
    ],
    "beforeShellExecution": [
      { "command": "node .cursor/hooks/block-generated.mjs", "failClosed": true }
    ]
  }
}
\`\`\`

\`.claude/settings.json\`:

\`\`\`json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell",
        "hooks": [
          {
            "type": "command",
            "command": "node \\"\${CLAUDE_PROJECT_DIR}/.cursor/hooks/block-generated.mjs\\""
          }
        ]
      }
    ]
  }
}
\`\`\`

## Spec tags and dialect files

A tag named \`readonly\` does nothing. \`readonly_lookup: true\` on \`options\` in \`datasource.yaml\` makes the generated class read-only. A \`readonly_lookup\` tag on the type is the same flag. A table that is not a readonly lookup still gets a full CRUD class plus \`createReadonly()\`. Optimistic concurrency is a service concern: \`update_by\` and \`delete_by\` enforce a token when a method option \`name\` is \`optimistic_concurrency\` and \`value\` is the token field.

\`datasource.sqlite.yaml\` replaces \`datasource.yaml\` for the sqlite generate. It does not merge. Every \`mapping\` that runtime needs has to be in that file too. A missing one fails with \`no such table\`.

Run \`version\`, then \`generate all\`.
`,
    "select-statement.md": `## Join read

A request to add a read method that joins tables, or to serve one endpoint instead of several calls, is one SelectStatement with joins. Fold the flat join rows into nested objects with NestedToObjectEnrichmentStrategy in TypeScript and C#. Do not group the rows by hand.

Entity names map to tables. Property names map to plain column names. A field is a path (\`Game.id\`, \`GameParent.name\`). Spell the property the way that language spells it (\`Game.gameParentId\` in TypeScript, \`Game.GameParentId\` in C#). The parallel aliases list names the result columns. A field that contains \`AS\` is rejected (\`must be a path\`). An unaliased column uses the last path segment, or an owner prefix when that name is already taken.

Open the connection with \`await ds.createConnection()\` in TypeScript, \`CreateConnection()\` in C#, and \`ds.bind_connection(None)\` in Rust. A view type with no table has no generated repository, so construct the ReadonlyRepository yourself. That view needs an \`is_id: true\` field or generate fails (\`must have is_id: true\`).

TypeScript is the reference.

\`\`\`typescript
const ENTITIES = [["Game", "games"], ["GameParent", "game_parents"], ["PuzzleGame", "puzzle_games"],
                  ["Resource", "resources"], ["GameCategory", "game_categories"], ["Category", "categories"]]
const PROPERTIES = [["gameParentId", "game_parent_id"], ["gameId", "game_id"], ["imageId", "image_id"],
                    ["categoryId", "category_id"], ["isDeleted", "is_deleted"], ["isEnabled", "is_enabled"]]

const joined = new SelectStatement({
  table: "Game",
  fields: ["Game.id", "Game.name", "GameParent.name", "Resource.location", "GameCategory.categoryId", "Category.name"],
  aliases: ["id", "name", "parentName", "imageLocation", "categoryId", "categoryName"],
  joins: [
    Join.inner("GameParent", "GameParent.id", "Game.gameParentId"),
    Join.left("GameCategory", "GameCategory.gameId", "Game.id"),
    Join.left("Category", "Category.id", "GameCategory.categoryId"),
  ],
  orderBy: [OrderBy.asc("Game.id"), OrderBy.asc("GameCategory.categoryId")],
})

class GameSummariesService extends ReadonlyRepository<GameSummary> {
  constructor(connection: IConnection) {
    super(connection, { type: GameSummary, entity: "Game",
      entityMapper: new DictionaryMapper(ENTITIES), propertyMappings: new DictionaryMapper(PROPERTIES) })
    this.addEnriched(
      { destinationProperty: "categories", sourceProperty: "id", relatedKey: "categoryId", type: "list" }, this,
      new NestedToObjectEnrichmentStrategy<GameSummary & { imageId: number | null }>({ key: "id", fields: {
        id: "id", name: "name", parentName: "parentName", thumbnailLocation: "imageLocation",
        categories: { key: "categoryId", fields: { id: "categoryId", name: "categoryName" } } } }))
  }
  override read() { return super.read(joined) }
}
\`\`\`

Add post-filtering or fill-ins inside that \`read\`. TypeMap field-name keys are the aliases. Extra mapped columns that are not on the view type need a cast, as in \`GameSummary & { imageId: number | null }\`.

C# is the same shape. Use \`Aliases = [...]\`, \`new Join(JoinKind.Left, table, left, right)\` or \`Join.Left\`, \`new NestedToObjectEnrichmentStrategy<T>(new TypeMap { Key, Fields })\`, and \`OrderBy = [OrderBy.Asc(...)]\`. A generated view type lacks extra join columns (\`gameDeleted\`, \`imageId\`). Use a private subclass as the repository row type, and hold that repository inside the service.

Rust uses the same statement (\`aliases: &[Some("id"), ...]\`, \`OrderBy::asc\`). NestedToObjectEnrichmentStrategy returns a nested group as one text string (\`categoryId=17,categoryName=Mountains\`), so group the rows by hand in Rust.

Property mappings stay plain column names. The mapper qualifies \`GameParent.name\` as \`game_parents.name\`. Mapping \`gameId\` to \`games.id\` makes every path that uses \`gameId\` resolve to \`games\`, which produced \`JOIN puzzle_games ON games.id = games.id\` and silently wrong data.

A where on a joined column names the parameter \`$games.is_deleted\`, and sqlite fails with \`near ".": syntax error\`. Filter that column in code.

A join matches two columns. A computed key such as \`name + '_thumbnail'\` cannot be joined. Read it with a second query and fill the value in code.

Print the SQL with \`repo.addMiddleware({ beforeCommand: (t) => console.log(t), afterCommand: () => {} })\`. Both functions are required. Compare the new endpoint with the existing one row by row. Categories have to be non-empty; an empty list hides a broken nesting. A scratch script with top-level await under tsx needs the \`.mts\` extension.
`,
  },
};

const TOPICS_LINKS = [
  ["Install packages", "downloading.md"],
  ["setup / add / remove / .env", "setup.md"],
  ["Generate from types.yaml and datasource.yaml", "generation.md"],
  ["Write services.yaml / generate services", "crud-service-methods.md"],
  ["Tree / graph view types", "tree-graph.md"],
  ["Seed rows in datasource_seeds.yaml", "generation.md"],
  ["Mappers and the read pipeline", "mappings.md"],
  ["Type converters", "type-converters.md"],
  ["Command", "command.md"],
  ["Reader", "reader.md"],
  ["Repositories overview", "repositories.md"],
  ["ReadonlyRepository", "readonly-repository.md"],
  ["CRUDRepository", "crud-repository.md"],
  ["BulkRepository", "bulk-repository.md"],
  ["Repository factories", "repository-factories.md"],
  ["AddEnriched / AddLinked", "enrichment.md"],
  ["Statements", "statements.md"],
  ["Where", "where.md"],
  ["Expressions", "expressions.md"],
  ["SelectStatement", "select-statement.md"],
  ["InsertStatement", "insert-statement.md"],
  ["UpdateStatement", "update-statement.md"],
  ["DeleteStatement", "delete-statement.md"],
  ["Other statements", "other-statements.md"],
  ["Example index", "examples.md"],
];

export const skillRouter = (dir = "") => {
  const href = (file) => `${dir}${file}`;
  return `---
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

${BANNER}# Datasources

C# is the reference. Rust and TypeScript match its call shape (\`Read\` / \`read\` / \`read\`).

Read one file below. Do not load the rest.

## Rules

- A select names PascalCase entity types and properties (\`Contact.FirstName\`), not table or column names.
- Read is convert, then map. Do not fold mapping into the converter.
- When writing code, find the closest row in [examples.md](${href("examples.md")}), open that language's snippet, and use the same objects the sample uses (connection, repository, enrichment). Include every type the sample defines.
- \`AddEnriched\` is a read fill. A \`List\` on a CRUD repository is also written with the parent. \`AddLinked\` reads the related repository and writes the association through the link repository. Register a child repository's own fills on that child, then register the child on the parent. Read [enrichment.md](${href("enrichment.md")}) before either call.
${SKILL_ONLY.rules.map((rule) => `- ${rule}`).join("\n")}

## Install and setup

Install the core package for the project language.

\`\`\`sh
npm install @deterministic-code/datasources
dotnet add package Datasources
cargo add datasources
\`\`\`

Then install dialects and write \`.env\`:

\`\`\`sh
npx @deterministic-code/datasources-cli setup --yes --languages ts|rust|csharp --datasources sqlite postgres
\`\`\`

\`--languages\` is the project language. \`--datasources\` is the engine (\`sqlite\`, \`postgres\`, \`mysql\`, \`sqlserver\`, \`oracle\`, and the other catalog names). \`add\` installs more engines later. Checked SQL dialects also install \`@deterministic-code/migraters\` and run \`migrate-init\`. Run \`setup\` without \`--yes\` for prompts. Provider package names are in [downloading.md](${href("downloading.md")}). Flags and \`.env\` are in [setup.md](${href("setup.md")}).

## Open one file

| Task | File |
| --- | --- |
${TOPICS_LINKS.map(([task, file]) => `| ${task} | [${file}](${href(file)}) |`).join("\n")}
`;
};

const outsideFences = (markdown, fn) =>
  markdown
    .split(CODE_FENCE)
    .map((chunk) => (chunk.startsWith("```") ? chunk : fn(chunk)))
    .join("");

const demoteHeadings = (markdown) =>
  outsideFences(markdown, (text) => text.replaceAll(/^(#{1,5}) /gm, (_, hashes) => `${hashes}# `));

const stripFrontmatter = (text) => text.replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n*/, "");

const dropHtml = (markdown) =>
  outsideFences(markdown, (text) =>
    text
      .replace(/<DialectSelector\s*\/>\n*/g, "")
      .replace(/<SkillPrompt\b[^>]*\/>\n*/g, "")
      .replace(/<SkillPrompt\b[^>]*>[\s\S]*?<\/SkillPrompt>\n*/g, "")
      .replace(/<\/?(?:div|a|img|span)[^>]*>\n*/g, ""),
  );

const escapeRe = (value) => value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

const extractSource = (markdown, { sections, intro = false } = {}) => {
  if (!sections) return markdown.trim();
  const parts = [];
  if (intro) {
    const first = markdown.search(/^## /m);
    if (first > 0) parts.push(markdown.slice(0, first).trim());
  }
  for (const title of sections) {
    const match = markdown.match(new RegExp(`^## ${escapeRe(title)}\\s*$`, "m"));
    if (!match) throw new Error(`Missing ## ${title}`);
    const start = match.index;
    const rest = markdown.slice(start + match[0].length);
    const next = rest.search(/^## /m);
    parts.push((next < 0 ? markdown.slice(start) : markdown.slice(start, start + match[0].length + next)).trim());
  }
  return parts.join("\n\n");
};

const readDoc = (base, path) => stripFrontmatter(readFileSync(join(base, "docs", path), "utf8"));

const normalizeHref = (href) => {
  let file = href.split("#")[0];
  if (file.startsWith("docs/")) file = file.slice(5);
  while (file.startsWith("./")) file = file.slice(2);
  while (file.startsWith("../")) file = file.slice(3);
  return file;
};

const pathMatches = (route, href) => {
  const file = normalizeHref(href);
  return route === file || route.endsWith(`/${file}`) || route.split("/").pop() === file;
};

const routesFor = (topics) => {
  const routes = [];
  for (const topic of topics) {
    for (const source of topic.sources) routes.push({ path: source.path, file: topic.file });
  }
  return [...HASH_ROUTES, ...routes];
};

const skillFor = (href, hash, routes, pages) => {
  const file = normalizeHref(href);
  const matches = routes.filter((route) => pathMatches(route.path, file));
  const hashed = hash ? matches.find((route) => route.hash === hash.slice(1)) : null;
  if (hashed) return hashed.file;
  const open = matches.find((route) => !route.hash);
  if (open) return open.file;
  if (matches[0]) return matches[0].file;
  const page = pages.find((entry) => pathMatches(entry.path, file));
  return `docs/${page?.path ?? file}`;
};

const rewriteLinks = (markdown, current, routes, pages) =>
  outsideFences(markdown, (text) =>
    text.replace(/\]\(([^)]+)\)/g, (full, href) => {
      if (href.startsWith("http") || href.startsWith("#")) return full;
      const [path, hash = ""] = href.split("#");
      if (!path.endsWith(".md")) return full;
      const target = skillFor(path, hash ? `#${hash}` : "", routes, pages);
      const suffix = hash ? `#${hash}` : "";
      if (target === current) return `](${suffix || "#"})`;
      return `](${target}${suffix})`;
    }),
  );

const packagesTable = () =>
  [
    "## Provider packages",
    "",
    "Install providers with `npx @deterministic-code/datasources-cli add <name>`. Do not invent package names.",
    "",
    "| Provider | npm | cargo | nuget |",
    "| --- | --- | --- | --- |",
    ...providers.map((name) => `| ${name} | ${catalog[name].npm} | ${catalog[name].cargo} | ${catalog[name].nuget} |`),
    "",
  ].join("\n");

const renderTopic = (topic, base, routes, pages) => {
  const parts = topic.sources.map((source) =>
    transformDialects(extractSource(readDoc(base, source.path), source), "readme"),
  );
  if (topic.extra === "packages") parts.push(packagesTable());
  const only = SKILL_ONLY.sections[topic.file];
  if (only) parts.push(only.trim());
  const nest = (part, index) => (index === 0 && !topic.title ? part : demoteHeadings(part));
  const body = topic.title
    ? `# ${topic.title}\n\n${parts.map((part) => (part.startsWith("##") ? part : demoteHeadings(part))).join("\n\n")}`
    : parts.map(nest).join("\n\n");
  return `${BANNER}${dropHtml(rewriteLinks(body.trim(), topic.file, routes, pages))}\n`;
};

const samplesIn = (markdown) => {
  const samples = [];
  for (const part of markdown.split(DOC_FENCE)) {
    if (!part.startsWith("~~~~")) {
      const lines = part.split("\n");
      let heading = null;
      let skip = 0;
      let inCode = false;
      for (const line of lines) {
        if (line.startsWith("```")) {
          if (!inCode) {
            const match = line.match(/^```([a-zA-Z0-9_+-]+)\s+(\S+#\S+)\s*$/);
            if (match) samples.push({ heading, lang: match[1], spec: match[2] });
          }
          inCode = !inCode;
        } else if (!inCode && (line.startsWith("::: prose") || line.startsWith("::: reference"))) skip++;
        else if (!inCode && line.trim() === ":::" && skip) skip--;
        else if (!inCode && !skip) {
          const title = line.match(/^###\s+(.+?)\s*$/);
          if (title) heading = title[1];
        }
      }
    }
  }
  return samples;
};

const walkMd = (dir) => {
  const files = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) files.push(...walkMd(path));
    else if (entry.name.endsWith(".md")) files.push(path);
  }
  return files;
};

const renderExamples = (base, pages) => {
  const byDoc = new Map();
  for (const doc of walkMd(join(base, "docs"))) {
    const rel = relative(base, doc).split("\\").join("/");
    if (SKIP_DOCS.has(rel)) continue;
    const seen = new Map();
    for (const sample of samplesIn(readFileSync(doc, "utf8"))) {
      if (!sample.heading) continue;
      const items = seen.get(sample.heading) ?? [];
      const pointer = parsePointer(sample.spec);
      const file = snippetFile({
        heading: sample.heading,
        sourcePath: pointer.path,
        name: pointer.name,
        lang: sample.lang,
      });
      if (!items.includes(file)) items.push(file);
      seen.set(sample.heading, items);
    }
    if (seen.size) byDoc.set(rel, seen);
  }
  const docOf = (path) => (path.startsWith("docs/") ? path : `docs/${path}`);
  const groups = [];
  const used = new Set();
  for (const page of uniquePages(pages)) {
    const doc = docOf(page.path);
    const items = byDoc.get(doc);
    if (!items) continue;
    used.add(doc);
    groups.push({ title: page.title, items });
  }
  for (const [doc, items] of byDoc) {
    if (used.has(doc)) continue;
    groups.push({ title: doc.replace(/^docs\//, "").replace(/\.md$/, ""), items });
  }
  const body = groups
    .map(
      (group) =>
        `## ${group.title}\n\n${[...group.items.entries()]
          .map(([title, files]) => `- ${title}\n${files.map((file) => `  - \`${file}\``).join("\n")}`)
          .join("\n")}`,
    )
    .join("\n\n");
  return `${BANNER}# Examples\n\nFind the closest title. Open that language's snippet. Topic files already include the expanded samples.\n\n${body}\n`;
};

export const renderSkill = (base = root) => {
  const { pages } = parseToc(readFileSync(join(base, "docs/toc.yaml"), "utf8"));
  const routes = routesFor(TOPICS);
  const files = { "SKILL.md": skillRouter() };
  for (const topic of TOPICS) files[topic.file] = renderTopic(topic, base, routes, pages);
  files["examples.md"] = renderExamples(base, pages);
  files["hooks/block-generated.mjs"] = readFileSync(join(base, "scripts/hooks/block-generated.mjs"), "utf8");
  return files;
};

const listFiles = (dir) =>
  existsSync(dir)
    ? readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
        const path = join(dir, entry.name);
        return entry.isDirectory() ? listFiles(path) : [path];
      })
    : [];

const pruneEmpty = (dir) => {
  if (!existsSync(dir)) return;
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (!entry.isDirectory()) continue;
    pruneEmpty(path);
    if (!readdirSync(path).length) rmSync(path, { recursive: true });
  }
};

const writeTree = (dir, files) => {
  mkdirSync(dir, { recursive: true });
  for (const [name, body] of Object.entries(files)) {
    const path = join(dir, name);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, body);
  }
  for (const path of listFiles(dir)) {
    const name = relative(dir, path).split("\\").join("/");
    if (!(name in files)) rmSync(path);
  }
  pruneEmpty(dir);
};

const checkTree = (dir, files) => {
  const errors = [];
  if (!existsSync(dir)) return [`${dir} is missing. Run npm run docs:skill.`];
  for (const [name, body] of Object.entries(files)) {
    const path = join(dir, name);
    if (!existsSync(path)) errors.push(`${path} is missing. Run npm run docs:skill.`);
    else if (readFileSync(path, "utf8") !== body) errors.push(`${path} is stale. Run npm run docs:skill.`);
  }
  for (const path of listFiles(dir)) {
    const name = relative(dir, path).split("\\").join("/");
    if (!(name in files)) errors.push(`${path} is extra. Run npm run docs:skill.`);
  }
  return errors;
};

export const applySkill = ({ check = false, base = root } = {}) => {
  const files = renderSkill(base);
  const topics = Object.fromEntries(Object.entries(files).filter(([name]) => name !== "SKILL.md"));
  const rootSkill = skillRouter("skills/");
  const rootPath = join(base, "SKILL.md");
  const copies = SKILL_ROOTS.filter((rel) => rel !== "skills").map((rel) => join(base, rel));
  const topicsDir = join(base, "skills");
  if (check) {
    const errors = [
      ...checkTree(topicsDir, topics),
      ...copies.flatMap((dir) => checkTree(dir, files)),
      ...(existsSync(rootPath) && readFileSync(rootPath, "utf8") === rootSkill
        ? []
        : [`${rootPath} is stale. Run npm run docs:skill.`]),
    ];
    if (errors.length) {
      for (const error of errors) console.error(error);
      process.exit(1);
    }
    return files;
  }
  writeFileSync(rootPath, rootSkill);
  writeTree(topicsDir, topics);
  for (const dir of copies) writeTree(dir, files);
  console.log(`Wrote SKILL.md and ${["skills", ...SKILL_ROOTS.filter((rel) => rel !== "skills")].join(" and ")}`);
  return files;
};

const main = process.argv[1] && fileURLToPath(import.meta.url) === pathToFileURL(process.argv[1]).pathname;
if (main || process.argv[1]?.endsWith("generate-skill.mjs"))
  applySkill({ check: process.argv.includes("--check") });
