import assert from "node:assert/strict";
import { describe, it } from "vitest";
import type { TypeField } from "@deterministic-code/deterministic-generators-common/parser";
import { createCasing } from "../../../code-generators/src/sql/common/default-casing.ts";
import { buildLiveTables, type LiveTable, type SqlTable } from "../../../code-generators/src/sql/common/sql-schema.ts";
import { renderSql } from "@deterministic-code/datasources-code-generators/common/sql-dialect";
import { schemaDiff } from "../../../code-generators/src/sql/common/schema-diff.ts";
import "./register-sql-generate.ts";

const field = (name: string, extra: Partial<TypeField> = {}): TypeField => ({
  name,
  type: extra.type ?? (name === "id" ? "integer" : "string"),
  kind: "primitive",
  base: extra.type ?? (name === "id" ? "integer" : "string"),
  isArray: false,
  isNullable: extra.isNullable ?? false,
  ...extra,
});

const table = (name: string, fields: TypeField[], extra: Partial<SqlTable> = {}): SqlTable => ({
  name,
  tags: ["datasource_type"],
  kind: "inherit",
  inherits: "set",
  fields,
  indexes: extra.indexes ?? [],
  uniqueIndexFields: extra.uniqueIndexFields ?? [],
  overlays: extra.overlays ?? [],
  ...(extra.mapping !== undefined ? { mapping: extra.mapping } : {}),
});

const snap = (tables: SqlTable[]) => {
  const naming = createCasing({}).naming;
  return { tables: buildLiveTables(tables, naming), naming };
};

const sql = (before: SqlTable[], after: SqlTable[]) =>
  schemaDiff("sqlite", snap(before), snap(after)).map((statement) => renderSql("sqlite", statement));

describe("schemaDiff", () => {
  it("creates an added table and drops a removed table", () => {
    const users = table("user", [field("id", { isId: true }), field("email")]);
    assert.equal(sql([], [users]).some((item) => item.startsWith("CREATE TABLE")), true);
    assert.deepEqual(sql([users], []), ['DROP TABLE IF EXISTS "users";']);
  });

  it("adds, drops, and renames columns", () => {
    const before = table("user", [field("id", { isId: true }), field("email")]);
    const added = table("user", [field("id", { isId: true }), field("email"), field("name")]);
    assert.equal(
      sql([before], [added]).some((item) => item.includes("ADD COLUMN")),
      true,
    );
    const dropped = table("user", [field("id", { isId: true })]);
    assert.equal(
      sql([before], [dropped]).some((item) => item.includes("DROP COLUMN")),
      true,
    );
    const renamed = table(
      "user",
      [field("id", { isId: true }), field("email")],
      { overlays: [{ name: "email", mapping: "email_address" }] },
    );
    assert.equal(
      sql([before], [renamed]).some((item) => item.includes("RENAME COLUMN")),
      true,
    );
  });

  it("skips alter when spec types compile to the same column", () => {
    const before = table("user", [field("id", { isId: true }), field("age", { type: "integer" })]);
    const after = table("user", [field("id", { isId: true }), field("age", { type: "unsignedinteger" })]);
    assert.deepEqual(sql([before], [after]), []);
  });

  it("rebuilds a sqlite audit table trigger when a foreign key target changes", () => {
    const users = table("user", [field("id", { isId: true })]);
    const accounts = table("account", [field("id", { isId: true })]);
    const audit = [
      field("id", { isId: true }),
      field("created", { type: "datetime" }),
      field("updated", { type: "datetime" }),
    ];
    const before = table("order", [...audit, field("user_id", { type: "integer", references: "user.id" })]);
    const after = table("order", [...audit, field("user_id", { type: "integer", references: "account.id" })]);
    const statements = sql([users, before], [accounts, after]);
    assert.equal(
      statements.some((item) => item.includes("INSERT INTO") && item.includes("orders__new")),
      true,
    );
    assert.equal(statements.some((item) => item.includes("CREATE TRIGGER")), true);
  });

  it("rebuilds a sqlite table when a foreign key target changes", () => {
    const users = table("user", [field("id", { isId: true })]);
    const accounts = table("account", [field("id", { isId: true })]);
    const before = table("order", [
      field("id", { isId: true }),
      field("user_id", { type: "integer", references: "user.id" }),
    ]);
    const after = table("order", [
      field("id", { isId: true }),
      field("user_id", { type: "integer", references: "account.id" }),
    ]);
    const statements = sql([users, before], [accounts, after]);
    assert.equal(
      statements.some((item) => item.includes("INSERT INTO") && item.includes("orders__new")),
      true,
    );
    assert.equal(statements.some((item) => item.includes("accounts")), true);
  });

  it("keeps a physical table when the type is renamed via mapping", () => {
    const before = table("user", [field("id", { isId: true }), field("email")]);
    const after = table("user_base", [field("id", { isId: true }), field("email")], { mapping: "user" });
    assert.deepEqual(sql([before], [after]), []);
  });

  it("rebuilds a sqlite table when a string column size changes", () => {
    const before = table("user", [field("id", { isId: true }), field("name", { type: "string", size: 128 })]);
    const after = table("user", [field("id", { isId: true }), field("name", { type: "string", size: 512 })]);
    const statements = schemaDiff("sqlite", snap([before]), snap([after]));
    assert.equal(statements.some((item) => item.constructor.name === "RebuildTableStatement"), true);
    assert.equal(statements.some((item) => item.constructor.name === "AlterTableStatement"), false);
    const sql = statements.map((statement) => renderSql("sqlite", statement)).join("\n");
    assert.match(sql, /VARCHAR\(512\)/);
    assert.match(sql, /PRAGMA defer_foreign_keys = ON/);
    assert.match(sql, /INSERT INTO "users" \([^)]+\) SELECT .+ FROM "users__new"/);
    assert.equal(sql.includes("RENAME TO"), false);
  });

  it("rebuilds a sqlite table when a column type changes", () => {
    const before = table("user", [field("id", { isId: true }), field("age", { type: "integer" })]);
    const after = table("user", [field("id", { isId: true }), field("age", { type: "string" })]);
    const statements = schemaDiff("sqlite", snap([before]), snap([after]));
    assert.equal(statements.some((item) => item.constructor.name === "RebuildTableStatement"), true);
    assert.equal(statements.some((item) => item.constructor.name === "AlterTableStatement"), false);
    const sql = statements.map((statement) => renderSql("sqlite", statement));
    assert.equal(sql.some((item) => item.includes("users__new") && item.includes("CAST")), true);
  });

  it("throws when the primary key changes", () => {
    const before = table("user", [field("id", { isId: true }), field("email")]);
    const after = table("user", [field("email", { isId: true }), field("id")]);
    assert.throws(() => sql([before], [after]), /primary key or identity/);
  });
});
