import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
export const generatorFile = join(root, "docs/public/generator.js");

export const generatorRequestPath = (url = "", base = "/") => {
  const path = (url.split("?")[0] ?? "").replace(/\/$/, "") || "/";
  const prefix = base.replace(/\/$/, "");
  return path === "/generator.js" || path === `${prefix}/generator.js`;
};

export const ensureGeneratorBundle = () => {
  const result = spawnSync(process.execPath, [join(root, "scripts/bundle-docs-generator.mjs")], {
    cwd: root,
    stdio: "inherit",
  });
  if (result.status) throw new Error("bundle-docs-generator failed");
};

export const generatorSource = () => {
  if (!existsSync(generatorFile)) ensureGeneratorBundle();
  return readFileSync(generatorFile);
};

export const sendGenerator = (req, res, next) => {
  if (!generatorRequestPath(req.url ?? "", process.env.DOCS_BASE ?? "/")) return next();
  const body = generatorSource();
  res.statusCode = 200;
  res.setHeader("Content-Type", "application/javascript; charset=utf-8");
  res.setHeader("Cache-Control", "no-store");
  res.end(body);
};
