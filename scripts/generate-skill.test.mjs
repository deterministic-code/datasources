import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { renderSkill, skillRouter, SKILL_ONLY, SKILL_REPO } from "./generate-skill.mjs";
import { MESSAGE } from "./hooks/block-generated.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const slug = (title) => title.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");

const files = renderSkill();

test("SKILL.md is under 500 lines", () => {
  assert.ok(files["SKILL.md"].split("\n").length < 500);
});

test("SKILL.md links exist", () => {
  for (const match of files["SKILL.md"].matchAll(/\]\(([^)]+)\)/g)) {
    const file = match[1].replace(/#.*$/, "");
    if (!file || file.startsWith("http")) continue;
    assert.ok(files[file], `missing ${file}`);
  }
});

test("topic files expand examples", () => {
  for (const [name, body] of Object.entries(files)) {
    if (name === "SKILL.md") continue;
    assert.doesNotMatch(body, /::: example/);
  }
  assert.match(files["command.md"], /```(?:csharp|typescript|rust)/);
});

test("downloading lists sqlite packages", () => {
  assert.match(files["downloading.md"], /@deterministic-code\/datasources-sqlite/);
  assert.match(files["downloading.md"], /datasources-sqlite/);
  assert.match(files["downloading.md"], /Datasources\.Sqlite/);
});

test("repo-root SKILL.md links into skills/", () => {
  const router = skillRouter("skills/");
  assert.match(router, /\]\(skills\/setup\.md\)/);
  assert.equal(SKILL_REPO, "deterministic-code/datasources");
});

test("skill query headings match evals.json", () => {
  const page = readFileSync(join(root, "docs/skill.md"), "utf8");
  const headings = [...page.matchAll(/^## (.+)$/gm)].map((match) =>
    slug(match[1].replace(/^\d+\.\s+/, "")),
  );
  const evals = JSON.parse(readFileSync(join(root, "docs/evals/evals.json"), "utf8")).evals;
  const ids = evals.map((item) => item.id);
  for (const heading of headings) assert.ok(ids.includes(heading), `missing eval ${heading}`);
  assert.equal(ids.length, headings.length);
});

test("flat to nested records how a dictionary lands on the parent", () => {
  assert.match(files["mappings.md"], /A dictionary field names a key column and a value column/);
  assert.match(files["mappings.md"], /Dictionary<string, TValue>/);
  assert.match(files["mappings.md"], /key` and `value` rows/);
  assert.match(files["mappings.md"], /record of the reader cell/);
});

test("a join read is one select folded by the nested mapper", () => {
  assert.match(files["SKILL.md"], /NestedToObjectEnrichmentStrategy/);
  assert.match(files["SKILL.md"], /select-statement\.md/);
  assert.match(files["select-statement.md"], /## Join read|### Join read/);
  assert.match(files["select-statement.md"], /must be a path/);
  assert.match(files["select-statement.md"], /game_parent_id/);
  assert.match(files["select-statement.md"], /bind_connection\(None\)/);
  assert.match(files["generation.md"], /readonly_lookup/);
  assert.match(files["generation.md"], /datasource\.sqlite\.yaml/);
});

test("skill-only text is appended outside the docs", () => {
  assert.match(files["SKILL.md"], /datasources-cli version/);
  assert.match(files["SKILL.md"], /generate all --dialect csharp\|typescript\|rust/);
  assert.match(files["generation.md"], /## After the spec changes/);
  assert.match(files["generation.md"], /datasources-cli version/);
  assert.match(files["generation.md"], /## Seeds/);
  assert.match(files["generation.md"], /datasource_seeds\.yaml/);
  assert.match(files["SKILL.md"], /datasource_seeds\.yaml/);
  assert.match(files["SKILL.md"], /Seed rows in datasource_seeds\.yaml/);
  assert.ok(SKILL_ONLY.rules.length > 0);
});

test("SKILL.md includes install, setup, and fail-fast generate all", () => {
  assert.match(files["SKILL.md"], /npm install @deterministic-code\/datasources/);
  assert.match(files["SKILL.md"], /dotnet add package Datasources/);
  assert.match(files["SKILL.md"], /cargo add datasources/);
  assert.match(files["SKILL.md"], /setup --yes --languages/);
  assert.match(files["SKILL.md"], /If `generate all` fails, stop immediately/);
  assert.match(files["SKILL.md"], /Do not patch generated code/);
  assert.match(files["generation.md"], /If `generate all` fails, stop immediately/);
});

test("the skill offers the generated-directory hook", () => {
  assert.match(files["SKILL.md"], /hooks install/);
  assert.match(files["SKILL.md"], /\.claude\/settings\.json/);
  assert.match(files["SKILL.md"], /\.cursor\/hooks\.json/);
  assert.match(files["generation.md"], /## Generated directory hook/);
  assert.match(files["setup.md"], /## Hooks|### Hooks/);
  assert.ok(files["generation.md"].includes(MESSAGE));
  assert.equal(files["hooks/block-generated.mjs"], readFileSync(join(root, "scripts/hooks/block-generated.mjs"), "utf8"));
});

test("tree and graph views are their own skill file", () => {
  assert.match(files["SKILL.md"], /tree-graph\.md/);
  assert.match(files["SKILL.md"], /Tree \/ graph view types/);
  assert.match(files["SKILL.md"], /view_type/);
  assert.match(files["SKILL.md"], /Do not hand-write TreeReadonlyEnrichmentStrategy/);
  assert.match(files["tree-graph.md"], /view_type, tree/);
  assert.match(files["tree-graph.md"], /node_edge/);
  assert.match(files["tree-graph.md"], /tags: \[datasource_type, many_to_many\]/);
  assert.doesNotMatch(files["generation.md"], /## Tree and graph views/);
  assert.doesNotMatch(files["generation.md"], /### Tree and graph views/);
});

test("skill documents writing and generating services.yaml", () => {
  assert.match(files["SKILL.md"], /Write services\.yaml \/ generate services/);
  assert.match(files["SKILL.md"], /services\.yaml/);
  assert.match(files["SKILL.md"], /crud-service-methods\.md/);
  assert.match(files["crud-service-methods.md"], /deterministic\/services\.yaml/);
  assert.match(files["crud-service-methods.md"], /tags: \[crud_service\]/);
  assert.match(files["crud-service-methods.md"], /name: create_model/);
  assert.match(files["crud-service-methods.md"], /generate all --dialect csharp/);
  assert.match(files["crud-service-methods.md"], /generate services --dialect csharp/);
  assert.match(files["generation.md"], /or `services\.yaml`/);
});

test("generated skill omits example queries", () => {
  assert.equal(files["skill-queries.md"], undefined);
  assert.doesNotMatch(files["SKILL.md"], /skill-queries/);
});
