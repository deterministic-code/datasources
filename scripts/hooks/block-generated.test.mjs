import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { MESSAGE, blocks, isGeneratedPath, shellWritesGenerated } from "./block-generated.mjs";

const script = join(dirname(fileURLToPath(import.meta.url)), "block-generated.mjs");

const hook = (payload) =>
  spawnSync(process.execPath, [script], { input: JSON.stringify(payload), encoding: "utf8" });

test("a generated directory is any path segment named generated", () => {
  assert.equal(isGeneratedPath("generated/typescript/repositories/ContactRepository.cs"), true);
  assert.equal(isGeneratedPath("/proj/samples/app/generated/csharp/Contact.cs"), true);
  assert.equal(isGeneratedPath("C:\\proj\\generated\\Foo.cs"), true);
  assert.equal(isGeneratedPath("src/datasources-register.ts"), false);
  assert.equal(isGeneratedPath("src/generated.ts"), false);
  assert.equal(isGeneratedPath("src/generated.rs"), true);
  assert.equal(isGeneratedPath("backend/rust/src/generated.rs"), true);
  assert.equal(isGeneratedPath("backend/rust/sql/sqlite/migrations/0002_a_up.sql"), true);
  assert.equal(isGeneratedPath("backend/rust/sql/mysql/migrations/"), true);
  assert.equal(isGeneratedPath("deterministic/version-20240101T000000Z-001/diff.yaml"), true);
  assert.equal(isGeneratedPath("deterministic/versions/identity/version-20240101T000000Z-001/diff.yaml"), true);
  assert.equal(isGeneratedPath("deterministic/custom/sqlite/001_add_notes_up.sql"), false);
  assert.equal(isGeneratedPath(".cursor/hooks/block-generated.mjs"), true);
});

test("edit tools under generated are blocked and other files are not", () => {
  assert.equal(blocks({ tool_name: "Write", tool_input: { path: "generated/Foo.cs", contents: "" } }), true);
  assert.equal(
    blocks({
      tool_name: "StrReplace",
      tool_input: { path: "samples/app/generated/csharp/Contact.cs", old_string: "a", new_string: "b" },
    }),
    true,
  );
  assert.equal(
    blocks({ tool_name: "Edit", tool_input: { file_path: "/proj/generated/Foo.cs", old_string: "a", new_string: "b" } }),
    true,
  );
  assert.equal(blocks({ tool_name: "Delete", tool_input: { path: "generated/Foo.cs" } }), true);
  assert.equal(blocks({ tool_name: "Write", tool_input: { path: "src/generated.rs", contents: "" } }), true);
  assert.equal(
    blocks({
      tool_name: "Write",
      tool_input: { path: "deterministic/version-20240101T000000Z-001/diff.yaml", contents: "" },
    }),
    true,
  );
  assert.equal(
    blocks({ tool_name: "Write", tool_input: { path: ".cursor/hooks/block-generated.mjs", contents: "" } }),
    true,
  );
  assert.equal(
    blocks({
      tool_name: "Write",
      tool_input: { path: ".claude/settings.json", contents: JSON.stringify({ hooks: {} }) },
    }),
    true,
  );
  assert.equal(
    blocks({
      tool_name: "Write",
      tool_input: {
        path: ".claude/settings.json",
        contents: JSON.stringify({ hooks: { PreToolUse: [{ hooks: [{ command: "node block-generated.mjs" }] }] } }),
      },
    }),
    false,
  );
  assert.equal(
    blocks({
      tool_name: "StrReplace",
      tool_input: {
        path: ".cursor/hooks.json",
        old_string: "block-generated.mjs",
        new_string: "other.mjs",
      },
    }),
    true,
  );
  assert.equal(blocks({ tool_name: "Write", tool_input: { path: "src/App.cs", contents: "see generated/Foo.cs" } }), false);
  assert.equal(
    blocks({
      tool_name: "Write",
      tool_input: { path: "deterministic/custom/sqlite/001_add_notes_up.sql", contents: "select 1;" },
    }),
    false,
  );
  assert.equal(blocks({ tool_name: "Write", tool_input: { path: "types.yaml", contents: "" } }), false);
  assert.equal(blocks({ tool_name: "Read", tool_input: { file_path: "generated/Foo.cs" } }), false);
});

test("shell writes under generated are blocked and the CLI is allowed", () => {
  assert.equal(shellWritesGenerated("echo x > generated/hack.cs"), true);
  assert.equal(shellWritesGenerated("rm -rf generated"), true);
  assert.equal(shellWritesGenerated("cp src/App.cs generated/App.cs"), true);
  assert.equal(shellWritesGenerated("cp generated/App.cs src/App.cs"), false);
  assert.equal(shellWritesGenerated("rg Contact generated"), false);
  assert.equal(shellWritesGenerated("cat generated/Foo.cs"), false);
  assert.equal(
    shellWritesGenerated("printf x > backend/rust/sql/sqlite/migrations/0002_a_up.sql"),
    true,
  );
  assert.equal(
    shellWritesGenerated("for d in backend/rust/sql/sqlite/migrations; do printf x > $d/a_up.sql; done"),
    true,
  );
  assert.equal(shellWritesGenerated("cd backend/rust/generated && rm foo.rs"), true);
  assert.equal(shellWritesGenerated("cp x backend/rust/sql/mysql/migrations/"), true);
  assert.equal(shellWritesGenerated("datasources-cli generate all && rm generated/x"), true);
  assert.equal(shellWritesGenerated("for x in 1; do rm generated/foo; done"), true);
  assert.equal(shellWritesGenerated("datasources-cli generate $(rm generated/x)"), true);
  assert.equal(
    shellWritesGenerated(
      "npx @deterministic-code/datasources-cli generate all --dialect typescript --output ./generated",
    ),
    false,
  );
  assert.equal(
    shellWritesGenerated(
      "npx @deterministic-code/datasources-cli generate all --output ./generated && echo x > generated/hack.cs",
    ),
    true,
  );
  assert.equal(shellWritesGenerated("npx @deterministic-code/datasources-cli generate all"), false);
  assert.equal(shellWritesGenerated("datasources-cli generate all"), false);
  assert.equal(shellWritesGenerated("datasources-cli version"), false);
  assert.equal(shellWritesGenerated("datasources-cli hooks install"), false);
  assert.equal(shellWritesGenerated("npm run cli -- generate all --dialect csharp"), false);
  assert.equal(shellWritesGenerated("cat generated/Foo.cs"), false);
  assert.equal(shellWritesGenerated("grep Contact generated/Foo.cs"), false);
  assert.equal(shellWritesGenerated("sqlite3 app.db 'select * from contacts'"), false);
  assert.equal(shellWritesGenerated("git status"), false);
  assert.equal(shellWritesGenerated("git add types.yaml"), false);
  assert.equal(shellWritesGenerated("git commit -m 'types'"), false);
});

test("cursor and claude both return the generate instruction", () => {
  const cursor = hook({ tool_name: "Write", tool_input: { path: "generated/Foo.cs", contents: "x" } });
  assert.equal(cursor.status, 0);
  assert.deepEqual(JSON.parse(cursor.stdout), {
    permission: "deny",
    user_message: MESSAGE,
    agent_message: MESSAGE,
  });
  assert.match(MESSAGE, /run version, then generate all/);

  const claude = hook({
    hook_event_name: "PreToolUse",
    tool_name: "Edit",
    tool_input: { file_path: "/proj/generated/Foo.cs", old_string: "a", new_string: "b" },
  });
  assert.equal(claude.status, 0);
  assert.deepEqual(JSON.parse(claude.stdout), {
    hookSpecificOutput: {
      hookEventName: "PreToolUse",
      permissionDecision: "deny",
      permissionDecisionReason: MESSAGE,
    },
  });

  const allow = hook({ tool_name: "Read", tool_input: { file_path: "src/App.cs" } });
  assert.equal(allow.status, 0);
  assert.deepEqual(JSON.parse(allow.stdout), { permission: "allow" });

  const empty = spawnSync(process.execPath, [script], { input: "", encoding: "utf8" });
  assert.equal(empty.status, 0);
  assert.equal(JSON.parse(empty.stdout).permission, "deny");
});
