import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, it } from "vitest";
import { CreateTableStatement, RebuildColumn, RebuildTableStatement } from "@deterministic-code/datasources";
import { dialectDriver, forgetDialects } from "./sql-dialect.ts";

const roots: string[] = [];

afterEach(() => {
  for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

const renameCwd = (): string => {
  const root = mkdtempSync(join(tmpdir(), "sql-dialect-cwd-"));
  roots.push(root);
  writeFileSync(join(root, "package.json"), "{}");
  const dir = join(root, "node_modules", "@deterministic-code", "datasources-sqlite");
  mkdirSync(dir, { recursive: true });
  writeFileSync(
    join(dir, "package.json"),
    JSON.stringify({ name: "@deterministic-code/datasources-sqlite", main: "index.cjs" }),
  );
  writeFileSync(
    join(dir, "index.cjs"),
    `exports.SqliteDriver = class SqliteDriver {
  statementRenderer = {
    render() { return 'ALTER TABLE "parents__new" RENAME TO "parents"'; },
    withNaming() { return this; },
  };
};
`,
  );
  return root;
};

describe("dialectDriver", () => {
  it("loads generator-adjacent sqlite ahead of a cwd rename stub", () => {
    forgetDialects();
    const sql = dialectDriver("sqlite", renameCwd()).statementRenderer!.render(
      new RebuildTableStatement(
        "parents",
        new CreateTableStatement("parents", []),
        [new RebuildColumn("id", "id")],
      ),
    );
    assert.match(sql, /PRAGMA defer_foreign_keys = ON/);
    assert.equal(sql.includes("RENAME TO"), false);
  });
});
