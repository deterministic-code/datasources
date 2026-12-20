import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { crateUses, sampleMisses } from "./sample-rust-crate-deps.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

test("datasources re-exports are not crate uses", () => {
  assert.deepEqual(crateUses("use datasources::uuid::Uuid;"), []);
  assert.deepEqual(crateUses("use datasources::rust_decimal::Decimal;"), []);
});

test("a bare crate path is a crate use", () => {
  assert.deepEqual(crateUses("uuid: uuid::Uuid"), ["uuid"]);
  assert.deepEqual(crateUses("fn decimal_text(value: rust_decimal::Decimal)"), ["rust_decimal"]);
});

test("rust samples that name uuid or rust_decimal declare those crates", () => {
  assert.deepEqual(sampleMisses(join(root, "samples/rust")), []);
});
