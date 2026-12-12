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
    testTimeout: 120_000,
    hookTimeout: 120_000,
    teardownTimeout: 120_000,
    exclude: ["**/node_modules/**", "**/dist/**", "**/*.integration.test.ts"],
    coverage: {
      provider: "v8",
      reporter: ["text", "json-summary"],
      include: ["src/**/*.ts"],
      exclude: [
        "src/**/*.test.ts",
        "src/**/*.integration.test.ts",
        "src/main.ts",
        "src/index.ts",
        "src/io.ts",
        "src/generate/CodeGenerationProvider.ts",
        "src/generate/IRepositoryGenerator.ts",
      ],
      thresholds: {
        lines: 100,
        branches: 100,
        functions: 100,
        statements: 100,
      },
    },
  },
});
