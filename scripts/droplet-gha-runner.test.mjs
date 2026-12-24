import assert from "node:assert/strict";
import { chmodSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const scripts = dirname(fileURLToPath(import.meta.url));
const root = join(scripts, "..");
const driver = join(scripts, "droplet-gha-runner.sh");
const runsOn = "runs-on: [self-hosted, linux, datasources]";
const sameRepo =
  "if: github.event_name != 'pull_request' || github.event.pull_request.head.repo.full_name == github.repository";

test("workflows run on the datasources self-hosted runner", () => {
  for (const file of [
    ".github/workflows/ci.yml",
    ".github/workflows/e2e.yml",
    ".github/workflows/pages.yml",
  ]) {
    const text = readFileSync(join(root, file), "utf8");
    assert.match(text, new RegExp(runsOn.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")));
    assert.equal(text.includes("ubuntu-latest"), false, file);
    assert.equal(text.includes("actions/setup-node"), false, file);
    assert.equal(text.includes("actions/setup-dotnet"), false, file);
    assert.equal(text.includes("dtolnay/rust-toolchain"), false, file);
  }
});

test("ci skips fork pull requests on the droplet", () => {
  const text = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.equal(text.includes(sameRepo), true);
});

test("host dotnet restores into the job temp NuGet cache", () => {
  for (const file of [".github/workflows/ci.yml", ".github/workflows/e2e.yml"]) {
    const text = readFileSync(join(root, file), "utf8");
    assert.equal(text.includes("NUGET_PACKAGES: ${{ runner.temp }}/nuget"), true, file);
  }
});

test("install script registers a datasources runner over SSH", () => {
  const text = readFileSync(driver, "utf8");
  assert.match(text, /: "\$\{DROPLET:\?/);
  assert.match(text, /gh api -X POST "repos\/\$\{repo\}\/actions\/runners\/registration-token"/);
  assert.match(text, /runner_user="gha"/);
  assert.match(text, /runuser -u "\$runner_user"/);
  assert.match(text, /cd .*\&\& \.\/svc\.sh install/);
  assert.match(text, /if \[ ! -f \.runner \]/);
  assert.match(text, /config\.sh --unattended --replace/);
  assert.match(text, /--labels/);
  assert.match(text, /label="datasources"/);
  assert.match(text, /ssh \$\{DROPLET_SSH:-\} "\$DROPLET"/);
});

test("DROPLET is required before any remote call", () => {
  chmodSync(driver, 0o755);
  const missingCmd = spawnSync("bash", [driver], { encoding: "utf8" });
  assert.notEqual(missingCmd.status, 0);
  assert.match(missingCmd.stderr, /usage:/);
  const missingHost = spawnSync("bash", [driver, "install"], {
    encoding: "utf8",
    env: { ...process.env, DROPLET: "" },
  });
  assert.notEqual(missingHost.status, 0);
  assert.match(missingHost.stderr, /DROPLET/);
});
