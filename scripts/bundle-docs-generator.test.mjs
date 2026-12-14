import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { generatorRequestPath } from "./docs-generator-asset.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const bundler = readFileSync(join(root, "scripts/bundle-docs-generator.mjs"), "utf8");

test("docs generator url is not a page route", () => {
  assert.equal(generatorRequestPath("/generator.js"), true);
  assert.equal(generatorRequestPath("/generator.js?cache=1"), true);
  assert.equal(generatorRequestPath("/datasources/generator.js", "/datasources/"), true);
  assert.equal(generatorRequestPath("/tools/generator"), false);
  assert.equal(generatorRequestPath("/tools/generator.js"), false);
});

test("docs generator bundler inlines schema templates", () => {
  assert.match(bundler, /schemaTmpl: await readFile\(join\(dir, "schema\.cs\.tmpl"\)/);
  assert.match(bundler, /schemaTmpl: await readFile\(join\(dir, "schema\.ts\.tmpl"\)/);
  assert.match(bundler, /schemaTmpl: await readFile\(join\(dir, "schema\.rs\.tmpl"\)/);
  assert.match(bundler, /schemaModTmpl: await readFile\(join\(dir, "schema_mod\.rs\.tmpl"\)/);
});
