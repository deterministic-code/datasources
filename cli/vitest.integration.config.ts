import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

const converter = (pack: string): string =>
  fileURLToPath(new URL(`./node_modules/@deterministic-code/${pack}/dist/deterministic-type-converter.js`, import.meta.url));

export default defineConfig({
  resolve: {
    alias: {
      "@deterministic-code/csharp-generators/deterministic-type-converter": converter("csharp-generators"),
      "@deterministic-code/typescript-generators/deterministic-type-converter": converter("typescript-generators"),
      "@deterministic-code/rust-generators/deterministic-type-converter": converter("rust-generators"),
    },
  },
  test: {
    include: ["src/**/*.integration.test.ts"],
  },
});
