import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    coverage: {
      provider: "v8",
      reporter: ["text", "json-summary"],
      include: ["src/**/*.ts"],
      exclude: [
        "src/index.ts",
        "src/**/*test.ts",
        "src/i-mysql-engine.ts",
        "src/scalar.ts",
        "src/connection-options.ts",
        "src/DefaultValueOptions.ts",
        "src/DefaultValueConverter.ts",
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
