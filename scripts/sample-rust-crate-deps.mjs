import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

export const CRATES = ["uuid", "rust_decimal"];

export const crateUse = (crate) => new RegExp(`(^|[^:\\w])${crate}::`);

export const crateUses = (text) => CRATES.filter((crate) => crateUse(crate).test(text));

const walk = (root, found = []) => {
  for (const entry of readdirSync(root, { withFileTypes: true })) {
    if (entry.name === "target" || entry.name === "node_modules") continue;
    const path = join(root, entry.name);
    if (entry.isDirectory()) {
      walk(path, found);
      continue;
    }
    if (entry.name.endsWith(".rs")) found.push(path);
  }
  return found;
};

export const missingCrates = (sampleDir) => {
  const toml = readFileSync(join(sampleDir, "Cargo.toml"), "utf8");
  const files = walk(sampleDir);
  return CRATES.filter((crate) => {
    const declared = new RegExp(`^${crate}\\s*=`, "m").test(toml);
    const used = files.some((file) => crateUse(crate).test(readFileSync(file, "utf8")));
    return used && !declared;
  });
};

export const sampleMisses = (rustRoot) =>
  readdirSync(rustRoot, { withFileTypes: true }).flatMap((entry) => {
    if (!entry.isDirectory()) return [];
    const dir = join(rustRoot, entry.name);
    if (!existsSync(join(dir, "Cargo.toml"))) return [];
    return missingCrates(dir).map((crate) => `${entry.name}: ${crate}`);
  });
