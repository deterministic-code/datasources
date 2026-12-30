import { join, resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { requireProviders } from "./catalog.ts";
import { cliDatasourcesRepo } from "./localRepo.ts";
import { missingProject } from "./detect.ts";
import { defaultDatasourceYaml } from "./generate/loadSpec.ts";
import type { Deps, Fs } from "./io.ts";
import { help, parseArgs } from "./parse.ts";
import { applyAddRemove, applySetup, starterTypesYaml, type Prompter } from "./setup.ts";

const cwd = "app";

const npmLocalInstall = (ran: string[]): string =>
  ran.find((line) => line.includes("npm install --install-links file:")) ?? "";

const mem = (
  entries: string[],
  files: Record<string, string> = {},
): { files: Record<string, string>; fs: Fs } => {
  const store = { ...files };
  return {
    files: store,
    fs: {
      readFile: async (path) => {
        const text = store[path];
        if (text === undefined) throw new Error("ENOENT");
        return text;
      },
      writeFile: async (path, text) => {
        store[path] = text;
      },
      readdir: async () => entries,
      unlink: async (path) => {
        delete store[path];
      },
    },
  };
};

const silentPrompt: Prompter = {
  select: async ({ default: def }) => def,
  checkbox: async ({ choices }) => choices.filter((c) => c.checked).map((c) => c.value),
  input: async ({ default: def }) => def,
  confirm: async ({ default: def }) => def,
};

const deps = (
  fs: Fs,
  extra: Partial<Deps> & { ran?: string[] } = {},
): Deps & { logs: string[]; errors: string[]; ran: string[] } => {
  const logs: string[] = [];
  const errors: string[] = [];
  const ran = extra.ran ?? [];
  return {
    fs,
    run: extra.run ?? (async (command, args) => {
      ran.push(`${command} ${args.join(" ")}`);
    }),
    log: extra.log ?? ((line) => logs.push(line)),
    err: extra.err ?? ((line) => errors.push(line)),
    prompt: extra.prompt ?? silentPrompt,
    logs,
    errors,
    ran,
  };
};

const exec = async (argv: string[], io: Deps, cwd = "."): Promise<number> => {
  try {
    const { command, flags } = parseArgs(argv, cwd);
    if (command.kind === "help") {
      io.log(help.trimEnd());
      return 0;
    }
    if (command.kind === "setup") await applySetup(flags, io, command.providers);
    else if (command.kind === "add")
      await applyAddRemove(
        flags,
        io,
        requireProviders(command.providers.length ? command.providers : (() => { throw new Error("Usage: datasources add --datasources <name...>"); })()),
        [],
      );
    else if (command.kind === "remove")
      await applyAddRemove(
        flags,
        io,
        [],
        requireProviders(command.providers.length ? command.providers : (() => { throw new Error("Usage: datasources remove --datasources <name...>"); })()),
      );
    else throw new Error(command.kind);
    return 0;
  } catch (error) {
    io.err(error instanceof Error ? error.message : "Unknown error");
    return 1;
  }
};

describe("setup", () => {
  const keys = ["INSTALLED_PROVIDERS", "PROVIDER", "DATASOURCE_URL"] as const;
  const previous: Record<string, string | undefined> = {};
  beforeEach(() => {
    for (const key of keys) {
      previous[key] = process.env[key];
      delete process.env[key];
    }
  });
  afterEach(() => {
    for (const key of keys) {
      if (previous[key] === undefined) delete process.env[key];
      else process.env[key] = previous[key];
    }
  });

  it("prints help", async () => {
    const io = deps(mem([]).fs);
    expect(await exec(["--help"], io, cwd)).toBe(0);
    expect(io.logs[0]).toMatch(/Usage:/);
  });

  it("sets up with --yes and installs missing providers", async () => {
    const { files, fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({ dependencies: {} }),
      [join(cwd, ".env.example")]: "INSTALLED_PROVIDERS=sqlite\nCUSTOM=keep\n",
    });
    const io = deps(fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "ts"], io)).toBe(0);
    expect(files[join(cwd, ".env")]).toMatch(/INSTALLED_PROVIDERS=sqlite/);
    expect(files[join(cwd, ".env")]).toMatch(/DATASOURCE_URL=sqlite:\/\/\/:memory:/);
    expect(files[join(cwd, ".env")]).toMatch(/CUSTOM=keep/);
    expect(io.ran[0]).toMatch(/npm install/);
    expect(io.ran[0]).toMatch(/@deterministic-code\/datasources-sqlite/);
    expect(io.ran[0]).not.toMatch(/better-sqlite3/);
    expect(io.ran).toContain("npm install --install-links @deterministic-code/migraters");
    expect(io.ran).toContain(
      "npx --yes --package @deterministic-code/migraters migrate-init --language typescript --dialect sqlite",
    );
    expect(files[join(cwd, "deterministic", "types.yaml")]).toBeUndefined();
    expect(files[join(cwd, ".cursor/hooks.json")]).toBeDefined();
  });

  it("skips the block-generated hook when declined", async () => {
    const { files, fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({
        dependencies: { "@deterministic-code/datasources-sqlite": "*" },
      }),
    });
    const io = deps(fs, {
      prompt: {
        ...silentPrompt,
        confirm: async ({ message, default: def }) => (message.includes("block-generated") ? false : def),
      },
    });
    expect(await exec(["setup", "--cwd", cwd], io)).toBe(0);
    expect(files[join(cwd, ".cursor/hooks.json")]).toBeUndefined();
  });

  it("skips the block-generated hook in the datasources repo", async () => {
    const { files, fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({
        dependencies: { "@deterministic-code/datasources-sqlite": "*" },
      }),
      [join(cwd, "scripts/generate-skill.mjs")]: "",
    });
    expect(await exec(["setup", "--yes", "--cwd", cwd], deps(fs))).toBe(0);
    expect(files[join(cwd, ".cursor/hooks.json")]).toBeUndefined();
    expect(files[join(cwd, ".claude/settings.json")]).toBeUndefined();
  });

  it("installs from this checkout with --local", async () => {
    const { fs } = mem(["package.json"], { [join(cwd, "package.json")]: JSON.stringify({ dependencies: {} }) });
    const io = deps(fs);
    expect(await exec(["setup", "--yes", "--local", "--cwd", cwd, "--languages", "ts", "--datasources", "sqlite"], io)).toBe(0);
    expect(io.ran.some((line) => line.includes("npm run build --prefix") && line.includes("typescript/providers/sqlite"))).toBe(
      true,
    );
    expect(npmLocalInstall(io.ran)).toMatch(/npm install --install-links/);
    expect(npmLocalInstall(io.ran)).toMatch(/file:.*typescript\/datasources/);
    expect(npmLocalInstall(io.ran)).toMatch(/file:.*typescript\/code-generators/);
    expect(npmLocalInstall(io.ran)).toMatch(/file:.*typescript\/providers\/sqlite/);
    expect(npmLocalInstall(io.ran)).toMatch(/@deterministic-code\/generators-common/);
    expect(io.ran.some((line) => line.includes("npm install --prefix") && line.includes("typescript/code-generators"))).toBe(false);
    expect(npmLocalInstall(io.ran)).not.toMatch(/npm install @deterministic-code\/datasources /);
    expect(io.ran).toContain(
      "npx --yes --package @deterministic-code/migraters migrate-init --language typescript --dialect sqlite",
    );
  });

  it("drops sample file: datasources specs before --local npm install", async () => {
    const { files, fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({
        dependencies: {
          tsx: "*",
          "@deterministic-code/datasources": "file:../../../typescript/datasources",
          "@deterministic-code/datasources-sqlite": "file:../../../typescript/providers/sqlite",
        },
      }),
      [join(cwd, "package-lock.json")]: "{}",
    });
    const io = deps(fs);
    expect(await exec(["setup", "--yes", "--local", "--cwd", cwd, "--languages", "ts", "--datasources", "sqlite"], io)).toBe(
      0,
    );
    expect(JSON.parse(files[join(cwd, "package.json")])).toEqual({ dependencies: { tsx: "*" } });
    expect(files[join(cwd, "package-lock.json")]).toBeUndefined();
    expect(npmLocalInstall(io.ran)).toMatch(/npm install --install-links/);
    expect(npmLocalInstall(io.ran)).toMatch(/file:.*typescript\/datasources/);
  });

  it("drops leftover file: datasources specs before published npm install", async () => {
    const { files, fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({
        dependencies: {
          "@deterministic-code/datasources": "file:../../../typescript/datasources",
          "@deterministic-code/datasources-code-generators": "file:../../../typescript/code-generators",
          "@deterministic-code/datasources-sqlite": "file:../../../typescript/providers/sqlite",
          "@deterministic-code/generators-common": "^0.0.1",
          "@deterministic-code/migraters": "^0.0.20",
        },
      }),
      [join(cwd, "package-lock.json")]: "{}",
    });
    const io = deps(fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "ts", "--datasources", "sqlite"], io)).toBe(0);
    expect(JSON.parse(files[join(cwd, "package.json")])).toEqual({
      dependencies: {
        "@deterministic-code/generators-common": "^0.0.1",
        "@deterministic-code/migraters": "^0.0.20",
      },
    });
    expect(files[join(cwd, "package-lock.json")]).toBeUndefined();
    expect(io.ran.some((line) => /npm install @deterministic-code\/datasources /.test(line))).toBe(true);
    expect(io.ran).toContain("npm install --install-links @deterministic-code/migraters");
  });

  it("does not install typescript generators in a rust cwd that listed file: datasources", async () => {
    const { files, fs } = mem(["Cargo.toml", "package.json"], {
      [join(cwd, "Cargo.toml")]: "[package]\nname = \"app\"\n",
      [join(cwd, "package.json")]: JSON.stringify({
        private: true,
        dependencies: {
          "@deterministic-code/datasources": "file:../../../typescript/datasources",
          "@deterministic-code/datasources-sqlite": "file:../../../typescript/providers/sqlite",
          "@deterministic-code/generators-common": "^0.0.1",
        },
      }),
    });
    const io = deps(fs);
    expect(await exec(["setup", "--yes", "--local", "--cwd", cwd, "--datasources", "sqlite"], io)).toBe(0);
    expect(JSON.parse(files[join(cwd, "package.json")]).dependencies).toEqual({});
    expect(io.ran.some((line) => line.includes("cargo add --path"))).toBe(true);
    expect(io.ran.some((line) => line.includes("code-generators"))).toBe(false);
  });

  it("drops sample cargo path datasources specs before --local cargo add", async () => {
    const { files, fs } = mem(["Cargo.toml"], {
      [join(cwd, "Cargo.toml")]: `[package]
name = "app"
version = "0.1.0"
edition = "2021"

[dependencies]
tokio = { version = "1", features = ["macros"] }
datasources = { version = "0.1.88", path = "../../../rust/datasources" }
datasources-mysql = { version = "0.1.88", path = "../../../rust/providers/mysql" }
datasources-sqlite = { version = "0.1.88", path = "../../../rust/providers/sqlite" }
`,
      [join(cwd, "Cargo.lock")]: "# lock",
    });
    const io = deps(fs);
    expect(await exec(["setup", "--yes", "--local", "--cwd", cwd, "--languages", "rust", "--datasources", "sqlite"], io)).toBe(
      0,
    );
    expect(files[join(cwd, "Cargo.toml")]).not.toMatch(/path = "\.\.\/\.\.\/\.\.\/rust/);
    expect(files[join(cwd, "Cargo.toml")]).toMatch(/tokio = /);
    expect(files[join(cwd, "Cargo.lock")]).toBe("# lock");
    expect(io.ran.some((line) => line.includes("cargo add --path") && line.includes("rust/datasources"))).toBe(true);
    expect(io.ran.some((line) => line.includes("cargo add --path") && line.includes("providers/sqlite"))).toBe(true);
  });

  it("drops cargo path specs when there is no Cargo.lock", async () => {
    const { files, fs } = mem(["Cargo.toml"], {
      [join(cwd, "Cargo.toml")]: `[package]
name = "app"
version = "0.1.0"
edition = "2021"

[dependencies]
datasources = { path = "../../../rust/datasources" }
`,
    });
    const io = deps(fs);
    expect(await exec(["setup", "--yes", "--local", "--cwd", cwd, "--languages", "rust", "--datasources", "sqlite"], io)).toBe(
      0,
    );
    expect(files[join(cwd, "Cargo.toml")]).not.toMatch(/path = /);
  });

  it("dry-run --local does not rewrite cargo path specs", async () => {
    const toml = `[package]
name = "app"
version = "0.1.0"
edition = "2021"

[dependencies]
datasources = { path = "../../../rust/datasources" }
`;
    const { files, fs } = mem(["Cargo.toml"], { [join(cwd, "Cargo.toml")]: toml });
    const io = deps(fs);
    expect(
      await exec(
        ["setup", "--yes", "--local", "--dry-run", "--cwd", cwd, "--languages", "rust", "--datasources", "sqlite"],
        io,
      ),
    ).toBe(0);
    expect(files[join(cwd, "Cargo.toml")]).toBe(toml);
  });

  it("does not uninstall when the consumer has no datasources packages", async () => {
    const { fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({ private: true, dependencies: { tsx: "*" } }),
    });
    const io = deps(fs);
    expect(await exec(["setup", "--yes", "--local", "--cwd", cwd, "--languages", "ts", "--datasources", "sqlite"], io)).toBe(0);
    expect(npmLocalInstall(io.ran)).toContain(`file:${resolve(cliDatasourcesRepo, "typescript/providers/sqlite")}`);
    expect(io.ran.some((line) => line.includes("npm uninstall"))).toBe(false);
  });

  it("writes package.json in a csharp cwd so --local npm install does not use the parent", async () => {
    const parent = JSON.stringify({ name: "root", dependencies: { keep: "1" } });
    const { files, fs } = mem(["App.csproj"], {
      [join(cwd, "App.csproj")]: `<PackageReference Include="Datasources" />`,
      "package.json": parent,
    });
    const io = deps(fs);
    expect(
      await exec(["setup", "--yes", "--local", "--cwd", cwd, "--languages", "csharp", "--datasources", "sqlite"], io),
    ).toBe(0);
    expect(files[join(cwd, "package.json")]).toMatch(/"private": true/);
    expect(files["package.json"]).toBe(parent);
    expect(io.ran.some((line) => /npm install --install-links file:.*typescript\/providers\/sqlite/.test(line))).toBe(true);
    expect(io.ran.some((line) => line.includes("dotnet add") && line.includes("reference"))).toBe(true);
  });

  it("writes package.json in a rust cwd so --local npm install does not use the parent", async () => {
    const parent = JSON.stringify({ name: "root", dependencies: { keep: "1" } });
    const { files, fs } = mem(["Cargo.toml"], {
      [join(cwd, "Cargo.toml")]: "[package]\nname = \"app\"\n",
      "package.json": parent,
    });
    const io = deps(fs);
    expect(
      await exec(["setup", "--yes", "--local", "--cwd", cwd, "--languages", "rust", "--datasources", "sqlite"], io),
    ).toBe(0);
    expect(files[join(cwd, "package.json")]).toMatch(/"private": true/);
    expect(files["package.json"]).toBe(parent);
    expect(io.ran.some((line) => /npm install --install-links file:.*typescript\/providers\/sqlite/.test(line))).toBe(true);
    expect(io.ran.some((line) => line.includes("cargo add --path"))).toBe(true);
  });

  it("setup and add --local run package managers against this checkout", async () => {
    const repo = cliDatasourcesRepo;
    const rust = mem(["Cargo.toml"], { [join(cwd, "Cargo.toml")]: "[package]\nname = \"app\"\n" });
    const rustIo = deps(rust.fs);
    expect(
      await exec(["setup", "--yes", "--local", "--cwd", cwd, "--languages", "rust", "--datasources", "sqlite"], rustIo),
    ).toBe(0);
    expect(rustIo.ran).toContain(`cargo add --path ${join(repo, "rust/datasources")}`);
    expect(rustIo.ran).toContain(`cargo add --path ${join(repo, "rust/providers/sqlite")}`);
    expect(rustIo.ran).not.toContain(`cargo add --path ${join(repo, "rust/datasources-tests")}`);

    const npmIo = deps(mem(["package.json"], { [join(cwd, "package.json")]: JSON.stringify({ dependencies: {} }) }).fs);
    expect(await exec(["setup", "--yes", "--local", "--cwd", cwd, "--languages", "ts", "--datasources", "sqlite"], npmIo)).toBe(0);
    expect(npmLocalInstall(npmIo.ran)).toContain("npm install --install-links");
    expect(npmLocalInstall(npmIo.ran)).toContain(`file:${join(repo, "typescript/datasources")}`);
    expect(npmLocalInstall(npmIo.ran)).toContain(`file:${join(repo, "typescript/providers/sqlite")}`);
    expect(npmIo.ran.some((line) => line.includes("npm install --prefix") && line.includes("typescript/code-generators"))).toBe(
      false,
    );

    const csIo = deps(mem(["App.csproj"], { [join(cwd, "App.csproj")]: `<PackageReference Include="Datasources" />` }).fs);
    expect(
      await exec(["setup", "--yes", "--local", "--cwd", cwd, "--languages", "csharp", "--datasources", "sqlite"], csIo),
    ).toBe(0);
    expect(csIo.ran.some((line) => line.includes("dotnet add") && line.includes(`reference ${join(repo, "csharp/Datasources/Datasources.csproj")}`))).toBe(true);
    expect(csIo.ran).toContain("dotnet restore App.csproj");
    expect(csIo.logs).toContain("$ dotnet restore App.csproj");

    const addIo = deps(mem(["Cargo.toml"], { [join(cwd, "Cargo.toml")]: "[package]\nname = \"app\"\n" }).fs);
    expect(await exec(["add", "--local", "--cwd", cwd, "--languages", "rust", "--datasources", "mysql"], addIo)).toBe(0);
    expect(addIo.ran).toContain(`cargo add --path ${join(repo, "rust/providers/mysql")}`);
    expect(addIo.ran).not.toContain(`cargo add --path ${join(repo, "rust/datasources-tests")}`);
  });

  it("inits migraters for checked SQL dialects and skips json-only", async () => {
    const sql = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({ dependencies: {} }),
      [join(cwd, ".env")]: "INSTALLED_PROVIDERS=sqlite,postgres\nDATASOURCE_URL=sqlite:///:memory:\n",
    });
    const sqlIo = deps(sql.fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "ts"], sqlIo)).toBe(0);
    expect(sqlIo.ran).toContain("npm install --install-links @deterministic-code/migraters");
    expect(sqlIo.ran).toContain(
      "npx --yes --package @deterministic-code/migraters migrate-init --language typescript --dialect sqlite --dialect postgres",
    );
    const json = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({ dependencies: { "@deterministic-code/datasources-json": "*" } }),
      [join(cwd, ".env")]: "INSTALLED_PROVIDERS=json\nDATASOURCE_URL=json://\n",
    });
    const jsonIo = deps(json.fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "ts"], jsonIo)).toBe(0);
    expect(jsonIo.ran.some((line) => line.includes("migraters") || line.includes("migrate-init"))).toBe(false);
    const dry = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({ dependencies: { "@deterministic-code/datasources-sqlite": "*" } }),
      [join(cwd, ".env")]: "INSTALLED_PROVIDERS=sqlite\nDATASOURCE_URL=sqlite:///:memory:\n",
    });
    const dryIo = deps(dry.fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--dry-run"], dryIo)).toBe(0);
    expect(dryIo.ran).toEqual([]);
    expect(dryIo.logs.some((line) => line.includes("migrate-init --language typescript --dialect sqlite"))).toBe(true);
    const addIo = deps(mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({ dependencies: { "@deterministic-code/datasources-sqlite": "*" } }),
      [join(cwd, ".env")]: "INSTALLED_PROVIDERS=sqlite\n",
    }).fs);
    expect(await exec(["add", "postgres", "--cwd", cwd, "--languages", "ts"], addIo)).toBe(0);
    expect(addIo.ran).toContain(
      "npx --yes --package @deterministic-code/migraters migrate-init --language typescript --dialect postgres",
    );
  });

  it("inits migraters when csharp or rust adds SQL dialects", async () => {
    const init = (language: string, dialects: string) =>
      `npx --yes --package @deterministic-code/migraters migrate-init --language ${language} --dialect ${dialects}`;
    const csharp = mem(["App.csproj"], { [join(cwd, ".env")]: "INSTALLED_PROVIDERS=\n" });
    const csharpIo = deps(csharp.fs);
    expect(await exec(["add", "sqlite", "postgres", "--cwd", cwd, "--languages", "csharp"], csharpIo)).toBe(0);
    expect(csharpIo.ran).toContain(
      "npm install @deterministic-code/datasources @deterministic-code/datasources-sqlite @deterministic-code/datasources-postgres",
    );
    expect(csharpIo.ran).toContain("npm install --install-links @deterministic-code/migraters");
    expect(csharpIo.ran).toContain(init("csharp", "sqlite --dialect postgres"));
    const rust = mem(["Cargo.toml"], { [join(cwd, ".env")]: "INSTALLED_PROVIDERS=\n" });
    const rustIo = deps(rust.fs);
    expect(await exec(["add", "sqlite", "postgres", "--cwd", cwd, "--languages", "rust"], rustIo)).toBe(0);
    expect(rustIo.ran).toContain(
      "npm install @deterministic-code/datasources @deterministic-code/datasources-sqlite @deterministic-code/datasources-postgres",
    );
    expect(rustIo.ran).toContain("npm install --install-links @deterministic-code/migraters");
    expect(rustIo.ran).toContain(init("rust", "sqlite --dialect postgres"));
    const json = mem(["App.csproj"], {
      [join(cwd, ".env")]: "INSTALLED_PROVIDERS=json\nDATASOURCE_URL=json://\n",
    });
    const jsonIo = deps(json.fs);
    expect(await exec(["add", "json", "--cwd", cwd, "--languages", "csharp"], jsonIo)).toBe(0);
    expect(jsonIo.ran.some((line) => line.includes("migraters") || line.includes("migrate-init"))).toBe(false);
    const setup = mem(["App.csproj"], {
      [join(cwd, ".env")]: "INSTALLED_PROVIDERS=sqlite\nDATASOURCE_URL=sqlite:///:memory:\n",
    });
    const setupIo = deps(setup.fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "csharp"], setupIo)).toBe(0);
    expect(setupIo.ran).toContain(
      "npx --yes --package @deterministic-code/migraters migrate-init --language csharp --dialect sqlite",
    );
    const csharpSetup = mem(["App.csproj"], { [join(cwd, ".env")]: "INSTALLED_PROVIDERS=\n" });
    const csharpSetupIo = deps(csharpSetup.fs);
    expect(
      await exec(
        ["setup", "--yes", "--cwd", cwd, "--languages", "csharp", "--datasources", "sqlite", "postgres"],
        csharpSetupIo,
      ),
    ).toBe(0);
    expect(csharpSetup.files[join(cwd, ".env")]).toMatch(/INSTALLED_PROVIDERS=sqlite,postgres/);
    expect(csharpSetupIo.ran).toContain(init("csharp", "sqlite --dialect postgres"));
    expect(csharpSetupIo.ran).toContain("dotnet add App.csproj package Datasources.Sqlite");
    expect(csharpSetupIo.ran).toContain("dotnet add App.csproj package Datasources.Postgres");
    expect(csharpSetupIo.ran.some((line) => /npm install/.test(line) && line.includes("postgres"))).toBe(true);
    const rustSetup = mem(["Cargo.toml"], { [join(cwd, ".env")]: "INSTALLED_PROVIDERS=\n" });
    const rustSetupIo = deps(rustSetup.fs);
    expect(
      await exec(
        ["setup", "--yes", "--cwd", cwd, "--languages", "rust", "--datasources", "sqlite", "postgres"],
        rustSetupIo,
      ),
    ).toBe(0);
    expect(rustSetup.files[join(cwd, ".env")]).toMatch(/INSTALLED_PROVIDERS=sqlite,postgres/);
    expect(rustSetupIo.ran).toContain(init("rust", "sqlite --dialect postgres"));
    expect(rustSetupIo.ran).toContain("cargo add datasources-postgres");
    expect(rustSetupIo.ran.some((line) => /npm install/.test(line) && line.includes("postgres"))).toBe(true);
    expect(await exec(["add", "postgres", "--cwd", cwd, "--languages", "rust"], rustSetupIo)).toBe(0);
    expect(rustSetupIo.ran).toContain("cargo add datasources-postgres");
    expect(rustSetupIo.ran).toContain(init("rust", "postgres"));
  });

  it("skips typescript setup when rust or csharp only has a stub package.json", async () => {
    const rust = mem(["Cargo.toml", "package.json"], {
      [join(cwd, "Cargo.toml")]: "[package]\nname = \"app\"\n",
      [join(cwd, "package.json")]: JSON.stringify({
        private: true,
        dependencies: { "@deterministic-code/datasources-cli": "*" },
      }),
    });
    const rustIo = deps(rust.fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--datasources", "sqlite"], rustIo)).toBe(0);
    expect(rustIo.ran.some((line) => line.includes("migrate-init --language typescript"))).toBe(false);
    expect(rustIo.ran.some((line) => line.includes("migrate-init --language rust --dialect sqlite"))).toBe(true);
    const both = mem(["Cargo.toml", "package.json"], {
      [join(cwd, "Cargo.toml")]: "[package]\nname = \"app\"\n",
      [join(cwd, "package.json")]: JSON.stringify({
        dependencies: { "@deterministic-code/datasources": "*" },
      }),
    });
    const bothIo = deps(both.fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--datasources", "sqlite"], bothIo)).toBe(0);
    expect(bothIo.ran.some((line) => line.includes("migrate-init --language typescript --dialect sqlite"))).toBe(
      true,
    );
    expect(bothIo.ran.some((line) => line.includes("migrate-init --language rust --dialect sqlite"))).toBe(true);
  });

  it("runs interactive setup and diffs add/remove", async () => {
    const { fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({
        dependencies: { "@deterministic-code/datasources-json": "*", "@deterministic-code/datasources-sqlite": "*" },
      }),
      [join(cwd, ".env")]: "INSTALLED_PROVIDERS=json,sqlite\nDATASOURCE_URL=json://\n",
    });
    const io = deps(fs, {
      prompt: {
        select: async () => "memory",
        checkbox: async () => ["memory"],
        input: async ({ default: def }) => def,
        confirm: async ({ default: def }) => def,
      },
    });
    expect(await exec(["setup", "--cwd", cwd], io)).toBe(0);
    expect(io.ran.some((line) => line.includes("uninstall") && line.includes("sqlite"))).toBe(true);
    expect(io.ran.some((line) => line.includes("datasources-memory"))).toBe(true);
    let asked = 0;
    const mixed = deps(mem(["package.json", "Cargo.toml"]).fs, {
      prompt: {
        select: async () => "",
        checkbox: async () => (++asked === 1 ? [] : ["sqlite"]),
        input: async ({ default: def }) => def,
        confirm: async () => false,
      },
    });
    expect(await exec(["setup", "--cwd", cwd], mixed)).toBe(0);
    expect(mixed.ran.some((line) => line.includes("npm install"))).toBe(true);
    expect(mixed.ran.some((line) => line.includes("cargo add"))).toBe(true);
  });

  it("adds and removes rust crates and writes the bind file", async () => {
    const toml = `datasources-json = { version = "0.1.0" }\n`;
    const { files, fs } = mem(["Cargo.toml"], {
      [join(cwd, "Cargo.toml")]: toml,
      [join(cwd, ".env")]: "INSTALLED_PROVIDERS=json\n",
    });
    const io = deps(fs);
    expect(await exec(["add", "sqlite", "--cwd", cwd, "--languages", "rust"], io)).toBe(0);
    expect(files[join(cwd, "Cargo.toml")]).toBe(toml);
    expect(files[join(cwd, ".env")]).toMatch(/INSTALLED_PROVIDERS=json,sqlite/);
    expect(io.ran).toContain("cargo add datasources");
    expect(io.ran).toContain("cargo add tokio --features macros,rt-multi-thread");
    expect(io.ran).toContain("cargo add datasources-sqlite");
    expect(io.ran).toContain(
      "npm install @deterministic-code/datasources @deterministic-code/datasources-sqlite",
    );
    expect(files[join(cwd, "datasources_providers.rs")]).toBe(
      `pub fn register() {
    datasources::register("json", std::sync::Arc::new(datasources_json::JsonDriver));
    datasources::register("sqlite", std::sync::Arc::new(datasources_sqlite::SqliteDriver));
}
`,
    );
    files[join(cwd, "Cargo.toml")] =
      `datasources-json = { version = "0.1.0" }\ndatasources-sqlite = { version = "0.1.0" }\n`;
    expect(await exec(["remove", "json", "--cwd", cwd, "--languages", "rust"], io)).toBe(0);
    expect(io.ran).toContain("cargo remove datasources-json");
    expect(files[join(cwd, "datasources_providers.rs")]).toBe(
      `pub fn register() {
    datasources::register("sqlite", std::sync::Arc::new(datasources_sqlite::SqliteDriver));
}
`,
    );
    const dry = deps(fs);
    expect(await exec(["remove", "sqlite", "--cwd", cwd, "--dry-run"], dry)).toBe(0);
    expect(dry.ran).toEqual([]);
    expect(dry.logs.some((line) => line.includes("cargo remove datasources-sqlite"))).toBe(true);
    expect(dry.logs.some((line) => line.includes("npm uninstall @deterministic-code/datasources-sqlite"))).toBe(true);
    expect(await exec(["add", "json", "--cwd", cwd], deps(mem(["Cargo.toml"]).fs))).toBe(0);
  });

  it("stops when a requested language has no project", async () => {
    const empty = mem([]);
    const csharp = deps(empty.fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "csharp"], csharp)).toBe(1);
    expect(csharp.errors).toEqual([missingProject("csharp")]);
    expect(csharp.ran).toEqual([]);
    expect(empty.files[join(cwd, ".env")]).toBeUndefined();
    const rust = deps(mem([]).fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "rust"], rust)).toBe(1);
    expect(rust.errors).toEqual([missingProject("rust")]);
    const ts = deps(mem([]).fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "ts"], ts)).toBe(1);
    expect(ts.errors).toEqual([missingProject("ts")]);
    const both = deps(mem([]).fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "csharp", "rust"], both)).toBe(1);
    expect(both.errors).toEqual([`${missingProject("csharp")}\n${missingProject("rust")}`]);
    expect(both.ran).toEqual([]);
    const dry = deps(mem([]).fs);
    expect(await exec(["setup", "--yes", "--dry-run", "--cwd", cwd, "--languages", "csharp"], dry)).toBe(1);
    expect(dry.logs.some((line) => line.includes("dotnet add"))).toBe(false);
    expect(await exec(["add", "sqlite", "--cwd", cwd, "--languages", "csharp"], deps(mem([]).fs))).toBe(1);
    const project = deps(mem(["App.csproj"]).fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "csharp"], project)).toBe(0);
    expect(project.ran).toContain("dotnet add App.csproj package Datasources");
    expect(project.ran).toContain("dotnet restore App.csproj");
    const sqliteOnly = deps(
      mem(["App.csproj"], {
        [join(cwd, "App.csproj")]: `<PackageReference Include="Datasources" />`,
      }).fs,
    );
    expect(
      await exec(
        ["setup", "--yes", "--cwd", cwd, "--languages", "csharp", "--datasources", "sqlite"],
        sqliteOnly,
      ),
    ).toBe(0);
    expect(sqliteOnly.ran).toContain("dotnet add App.csproj package Datasources.Sqlite");
    expect(sqliteOnly.ran).toContain("dotnet restore App.csproj");
    expect(sqliteOnly.ran).toContain(
      "npm install @deterministic-code/datasources @deterministic-code/datasources-sqlite",
    );
    const props = mem(["App.csproj"]);
    expect(
      await exec(
        ["setup", "--yes", "--cwd", cwd, "--languages", "csharp", "--datasources", "sqlite"],
        deps(props.fs),
      ),
    ).toBe(0);
    expect(props.files[join(cwd, "Directory.Build.props")]).toContain("node_modules/**");
  });

  it("writes process DATASOURCE_URL into .env", async () => {
    const previous = {
      INSTALLED_PROVIDERS: process.env.INSTALLED_PROVIDERS,
      PROVIDER: process.env.PROVIDER,
      DATASOURCE_URL: process.env.DATASOURCE_URL,
    };
    process.env.INSTALLED_PROVIDERS = "sqlite";
    process.env.PROVIDER = "sqlite";
    process.env.DATASOURCE_URL = "sqlite:///./app.sqlite";
    try {
      const { files, fs } = mem(["App.csproj"]);
      const io = deps(fs);
      expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "csharp"], io)).toBe(0);
      expect(io.errors).toEqual([]);
      expect(files[join(cwd, ".env")]).toMatch(/INSTALLED_PROVIDERS=sqlite/);
      expect(files[join(cwd, ".env")]).toMatch(/PROVIDER=sqlite/);
      expect(files[join(cwd, ".env")]).toMatch(/DATASOURCE_URL=sqlite:\/\/\/\.\/app\.sqlite/);
    } finally {
      if (previous.INSTALLED_PROVIDERS === undefined) delete process.env.INSTALLED_PROVIDERS;
      else process.env.INSTALLED_PROVIDERS = previous.INSTALLED_PROVIDERS;
      if (previous.PROVIDER === undefined) delete process.env.PROVIDER;
      else process.env.PROVIDER = previous.PROVIDER;
      if (previous.DATASOURCE_URL === undefined) delete process.env.DATASOURCE_URL;
      else process.env.DATASOURCE_URL = previous.DATASOURCE_URL;
    }
  });

  it("installs requested providers when the url scheme is not a catalog name", async () => {
    const { fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({ dependencies: {} }),
      [join(cwd, ".env")]: "DATASOURCE_URL=acme://x\n",
    });
    const io = deps(fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "ts", "--datasources", "sqlite"], io)).toBe(0);
    expect(io.ran.some((line) => /npm install/.test(line) && line.includes("datasources-sqlite"))).toBe(true);
  });

  it("dry-runs csharp without writing env", async () => {
    const { files, fs } = mem(["App.csproj"], {
      [join(cwd, "App.csproj")]: `<PackageReference Include="Datasources.Json" />`,
    });
    const io = deps(fs);
    expect(
      await exec(["add", "xml", "--cwd", cwd, "--dry-run"], io),
    ).toBe(0);
    expect(io.ran).toEqual([]);
    expect(io.logs.some((line) => line.includes("dotnet add"))).toBe(true);
    expect(files[join(cwd, ".env")]).toBeUndefined();
    expect(await exec(["setup", "--yes", "--dry-run", "--cwd", cwd], deps(fs))).toBe(0);
    expect(files[join(cwd, ".env")]).toBeUndefined();
  });

  it("reads csharp installed packages and rust without a toml", async () => {
    const sln = mem(["App.sln"]);
    expect(await exec(["add", "json", "--cwd", cwd, "--dry-run"], deps(sln.fs))).toBe(0);
    const rust = mem(["Cargo.toml"]);
    expect(await exec(["add", "json", "--cwd", cwd, "--dry-run"], deps(rust.fs))).toBe(0);
    expect(rust.files[join(cwd, "Cargo.toml")]).toBeUndefined();
  });

  it("scaffolds a deterministic directory when setup confirms", async () => {
    const { files, fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({
        dependencies: { "@deterministic-code/datasources-sqlite": "*" },
      }),
    });
    const io = deps(fs);
    expect(await exec(["setup", "--cwd", cwd], io)).toBe(0);
    expect(files[join(cwd, "deterministic", "types.yaml")]).toBe(starterTypesYaml);
    expect(files[join(cwd, "deterministic", "datasource.yaml")]).toBe(defaultDatasourceYaml);
  });

  it("writes types.yaml without replacing an existing datasource.yaml", async () => {
    const kept = "version: 1.0.0\ntypes: []\n";
    const { files, fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({
        dependencies: { "@deterministic-code/datasources-sqlite": "*" },
      }),
      [join(cwd, "deterministic", "datasource.yaml")]: kept,
    });
    const io = deps(fs);
    expect(await exec(["setup", "--cwd", cwd], io)).toBe(0);
    expect(files[join(cwd, "deterministic", "types.yaml")]).toBe(starterTypesYaml);
    expect(files[join(cwd, "deterministic", "datasource.yaml")]).toBe(kept);
  });

  it("leaves an existing types.yaml alone", async () => {
    const kept = "version: 1.0.0\ntypes: []\n";
    const { files, fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({
        dependencies: { "@deterministic-code/datasources-sqlite": "*" },
      }),
      [join(cwd, "deterministic", "types.yaml")]: kept,
    });
    const io = deps(fs, {
      prompt: {
        ...silentPrompt,
        confirm: async ({ message }) => {
          if (message.includes("deterministic")) throw new Error("should not ask to scaffold");
          return true;
        },
      },
    });
    expect(await exec(["setup", "--cwd", cwd], io)).toBe(0);
    expect(files[join(cwd, "deterministic", "types.yaml")]).toBe(kept);
    expect(files[join(cwd, "deterministic", "datasource.yaml")]).toBeUndefined();
  });

  it("logs scaffold paths on dry-run without writing them", async () => {
    const { files, fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({
        dependencies: { "@deterministic-code/datasources-sqlite": "*" },
      }),
    });
    const io = deps(fs);
    expect(await exec(["setup", "--cwd", cwd, "--dry-run"], io)).toBe(0);
    expect(io.logs).toContain(join(cwd, "deterministic", "types.yaml"));
    expect(io.logs).toContain(join(cwd, "deterministic", "datasource.yaml"));
    expect(files[join(cwd, "deterministic", "types.yaml")]).toBeUndefined();
    expect(files[join(cwd, "deterministic", "datasource.yaml")]).toBeUndefined();
  });

  it("installs selected providers even when they already look installed", async () => {
    const { fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({
        dependencies: { "@deterministic-code/datasources-sqlite": "*" },
      }),
    });
    const io = deps(fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd], io)).toBe(0);
    expect(io.ran).toEqual([
      "npm install @deterministic-code/datasources @deterministic-code/datasources-sqlite",
      "npm install --install-links @deterministic-code/migraters",
      "npx --yes --package @deterministic-code/migraters migrate-init --language typescript --dialect sqlite",
    ]);
    const csharp = deps(
      mem(["App.csproj"], {
        [join(cwd, "App.csproj")]:
          `<ProjectReference Include="Datasources.csproj" />\n<ProjectReference Include="Datasources.Sqlite.csproj" />`,
      }).fs,
    );
    expect(
      await exec(["setup", "--yes", "--cwd", cwd, "--languages", "csharp", "--datasources", "sqlite"], csharp),
    ).toBe(0);
    expect(csharp.ran.some((line) => line.includes("dotnet add") && line.includes("package"))).toBe(false);
    expect(csharp.ran).toContain("dotnet restore App.csproj");
    expect(csharp.ran).toContain(
      "npm install @deterministic-code/datasources @deterministic-code/datasources-sqlite",
    );
  });

  it("runs package managers and does not write manifest entries", async () => {
    const csproj = `<Project Sdk="Microsoft.NET.Sdk" />\n`;
    const { files, fs } = mem(["App.csproj"], { [join(cwd, "App.csproj")]: csproj });
    const io = deps(fs);
    expect(
      await exec(
        ["setup", "--yes", "--cwd", cwd, "--languages", "csharp", "--datasources", "sqlite", "mysql"],
        io,
      ),
    ).toBe(0);
    expect(files[join(cwd, "App.csproj")]).toBe(csproj);
    expect(io.logs).toContain("$ dotnet add App.csproj package Datasources.Sqlite");
    expect(io.logs).toContain("$ dotnet add App.csproj package Datasources.Mysql");
    expect(io.logs).toContain("$ dotnet restore App.csproj");
    expect(io.ran).toContain("dotnet add App.csproj package Datasources.Sqlite");
    expect(io.ran).toContain("dotnet add App.csproj package Datasources.Mysql");
    expect(io.ran).toContain("dotnet restore App.csproj");
    expect(io.ran.some((line) => line.includes("nuget restore"))).toBe(false);
    const pkg = JSON.stringify({ dependencies: {} });
    const npm = mem(["package.json"], { [join(cwd, "package.json")]: pkg });
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "ts", "--datasources", "sqlite"], deps(npm.fs))).toBe(
      0,
    );
    expect(npm.files[join(cwd, "package.json")]).toBe(pkg);
    const toml = "[package]\nname = \"app\"\n";
    const rust = mem(["Cargo.toml"], { [join(cwd, "Cargo.toml")]: toml });
    const rustIo = deps(rust.fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "rust", "--datasources", "sqlite"], rustIo)).toBe(
      0,
    );
    expect(rust.files[join(cwd, "Cargo.toml")]).toBe(toml);
    expect(rustIo.logs.some((line) => line.startsWith("$ cargo add"))).toBe(true);
  });

  it("unions settings.yaml datasources on --yes without using settingsFrom defaults", async () => {
    const { files, fs } = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({ dependencies: {} }),
      [join(cwd, "deterministic", "settings.yaml")]:
        "settings:\n  backend:\n    datasources: sqlite,mysql,postgres\n",
    });
    const io = deps(fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "ts", "--datasources", "sqlite"], io)).toBe(0);
    expect(files[join(cwd, ".env")]).toMatch(/INSTALLED_PROVIDERS=sqlite,mysql,postgres/);
    expect(io.ran.some((line) => /npm install/.test(line) && line.includes("datasources-mysql"))).toBe(true);
    expect(io.ran.some((line) => /npm install/.test(line) && line.includes("datasources-postgres"))).toBe(true);
    const json = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({ dependencies: { "@deterministic-code/datasources-json": "*" } }),
      [join(cwd, ".env")]: "INSTALLED_PROVIDERS=json\nDATASOURCE_URL=json://\n",
    });
    const jsonIo = deps(json.fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "ts"], jsonIo)).toBe(0);
    expect(json.files[join(cwd, ".env")]).toMatch(/INSTALLED_PROVIDERS=json/);
    expect(jsonIo.ran.some((line) => line.includes("datasources-sqlite"))).toBe(false);
    const emptySettings = mem(["package.json"], {
      [join(cwd, "package.json")]: JSON.stringify({ dependencies: {} }),
      [join(cwd, "deterministic", "settings.yaml")]: "settings:\n  languages:\n    typescript:\n      casing:\n        fields: camel\n",
    });
    const emptyIo = deps(emptySettings.fs);
    expect(await exec(["setup", "--yes", "--cwd", cwd, "--languages", "ts", "--datasources", "json"], emptyIo)).toBe(0);
    expect(emptySettings.files[join(cwd, ".env")]).toMatch(/INSTALLED_PROVIDERS=json/);
  });

  it("returns errors for bad usage", async () => {
    const io = deps(mem(["package.json"]).fs);
    expect(await exec(["add"], io, cwd)).toBe(1);
    expect(io.errors[0]).toMatch(/Usage: datasources add/);
    expect(await exec(["wat"], io, cwd)).toBe(1);
    expect(await exec(["add", "sqlite"], deps(mem([]).fs), cwd)).toBe(1);
    const mixed = deps(mem(["package.json", "Cargo.toml"]).fs);
    expect(await exec(["add", "sqlite"], mixed, cwd)).toBe(0);
    expect(mixed.ran.some((line) => line.includes("npm install"))).toBe(true);
    expect(mixed.ran.some((line) => line.includes("cargo add datasources-sqlite"))).toBe(true);
  });

  it("maps non-Error throws to a generic message", async () => {
    const io = deps(mem(["package.json"]).fs, {
      run: async () => {
        throw "boom";
      },
    });
    expect(await exec(["add", "json", "--cwd", cwd], io)).toBe(1);
    expect(io.errors[0]).toBe("Unknown error");
  });
});
