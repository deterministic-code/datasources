import assert from "node:assert/strict";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";
import { fileURLToPath } from "node:url";

const scripts = dirname(fileURLToPath(import.meta.url));
const root = join(scripts, "..");
const driver = join(scripts, "ci-docker-cleanup.sh");
const cleanup = "bash scripts/ci-docker-cleanup.sh";

const runDriver = () => {
  const home = mkdtempSync(join(tmpdir(), "ci-docker-cleanup-"));
  const bin = join(home, "bin");
  const log = join(home, "docker.log");
  mkdirSync(bin);
  writeFileSync(
    join(bin, "docker"),
    `#!/bin/sh
printf 'CMD %s\\n' "$*" >> "$DOCKER_LOG"
exit 0
`,
  );
  chmodSync(join(bin, "docker"), 0o755);
  writeFileSync(
    join(bin, "df"),
    `#!/bin/sh
printf 'CMD df %s\\n' "$*" >> "$DOCKER_LOG"
exit 0
`,
  );
  chmodSync(join(bin, "df"), 0o755);
  return {
    log,
    result: spawnSync("bash", [driver], {
      encoding: "utf8",
      env: {
        ...process.env,
        PATH: `${bin}:${process.env.PATH}`,
        DOCKER_LOG: log,
      },
    }),
  };
};

test("cleanup prunes unused docker containers, named volumes, dangling images, networks, and build cache", () => {
  chmodSync(driver, 0o755);
  const { log, result } = runDriver();
  assert.equal(result.status, 0, result.stderr);
  const text = readFileSync(log, "utf8");
  assert.match(text, /^CMD container prune -f$/m);
  assert.match(text, /^CMD volume prune -af$/m);
  assert.match(text, /^CMD image prune -f$/m);
  assert.match(text, /^CMD network prune -f$/m);
  assert.match(text, /^CMD builder prune -f$/m);
  assert.equal(text.includes("container prune -af"), false);
  assert.equal(text.includes("image prune -af"), false);
  assert.equal(text.includes("system prune"), false);
});

test("cleanup fails when docker is missing", () => {
  const home = mkdtempSync(join(tmpdir(), "ci-docker-cleanup-missing-"));
  const result = spawnSync("/bin/bash", [driver], {
    encoding: "utf8",
    env: { ...process.env, PATH: home },
  });
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /docker is required/);
});

test("every CI job runs docker cleanup after checkout", () => {
  for (const file of [
    ".github/workflows/ci.yml",
    ".github/workflows/e2e.yml",
    ".github/workflows/pages.yml",
  ]) {
    const text = readFileSync(join(root, file), "utf8");
    const jobs = text.slice(text.indexOf("\njobs:\n")).split(/\n  [A-Za-z0-9_-]+:\n/).slice(1);
    assert.ok(jobs.length > 0, file);
    for (const job of jobs) {
      assert.match(job, /uses: actions\/checkout@v4/, file);
      const checkout = job.indexOf("uses: actions/checkout@v4");
      const cleanupAt = job.indexOf(cleanup);
      assert.ok(cleanupAt > checkout, `${file} runs cleanup after checkout`);
    }
  }
});
