import { describe, expect, it } from "vitest";
import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { DeterministicParser } from "@deterministic-code/deterministic-generators-common/parser";
import { deterministic } from "./DeterministicProvider.ts";
import { planRepositories } from "./RepositoryPlan.ts";
import { createInputColumns, omittedCreateInputFields, requireEngineCreateDefaults, tableOf, withCreateInputDrops } from "./createInput.ts";

const files = {
  "types.yaml": `version: 1.0.0
types:
  - base:
      fields:
        - id:
            type: integer
            is_id: true
        - uuid:
            type: uuid
            default_value: NewId
        - created:
            type: datetime
            default_value: UtcNow
        - name:
            type: string
        - is_enabled:
            type: boolean
            default_value: true
  - role:
      tags: [datasource_type]
      inherits: base
  - role_create:
      tags: [view_type, create_input]
      inherits: role
`,
  "datasource.yaml": `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types:
  - base:
      fields:
        - id:
            include_in_create: false
        - uuid:
            include_in_create: false
        - created:
            include_in_create: false
`,
};

describe("create_input columns", () => {
  it("omits identity and include_in_create false columns", async () => {
    const spec = await DeterministicParser(memoryReader(files)).parse({});
    const role = spec.expandedTypes.find((type) => type.name === "role")!;
    expect(createInputColumns(role, tableOf(spec, role)).map((field) => field.name)).toEqual(["name", "is_enabled"]);
    expect(omittedCreateInputFields(role, tableOf(spec, role))).toEqual(["id", "uuid", "created"]);
  });

  it("does not overlay the datasource repository with the create_input view", async () => {
    const spec = await DeterministicParser(memoryReader(files)).parse({});
    const names = planRepositories(spec, "csharp", {}).map((model) => model.specName);
    expect(names).toEqual(["role"]);
  });

  it("skips malformed yaml entries while injecting remove_fields", async () => {
    const wrapped = await withCreateInputDrops(
      memoryReader({ ...files, "services.yaml": "version: 1.0.0\nservices: []\n" }),
      {},
    );
    expect(await wrapped.read("services.yaml")).toContain("services:");
    await expect(wrapped.exists("types.yaml")).resolves.toBe(true);
    const extra = {
      ...files,
      "other.yaml": `types:
  - null
  - {}
  - role_create: null
  - role_create:
      tags: [view_type, create_input]
`,
    };
    const mixed = await withCreateInputDrops(memoryReader(extra), {});
    const text = await mixed.read("other.yaml");
    expect(text).toMatch(/remove_fields/);
  });

  it("leaves types.yaml unchanged when there is no create_input", async () => {
    const plain = {
      "types.yaml": `version: 1.0.0
types:
  - role:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
`,
    };
    const reader = memoryReader(plain);
    const wrapped = await withCreateInputDrops(reader, {});
    expect(wrapped).toBe(reader);
  });

  it("rejects a create_input with no inherit or an unknown parent", async () => {
    await expect(
      withCreateInputDrops(
        memoryReader({
          "types.yaml": `version: 1.0.0
types:
  - role_create:
      tags: [view_type, create_input]
      fields:
        - name:
            type: string
`,
        }),
        {},
      ),
    ).rejects.toThrow(/must inherit a datasource_type/);
    await expect(
      withCreateInputDrops(
        memoryReader({
          "types.yaml": `version: 1.0.0
types:
  - role_create:
      tags: [view_type, create_input]
      inherits: missing
`,
        }),
        {},
      ),
    ).rejects.toThrow(/unknown inherit 'missing'/);
  });

  it("rejects a create_input that is not a view over a datasource type", async () => {
    const missingView = {
      "types.yaml": `version: 1.0.0
types:
  - role:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
  - role_create:
      tags: [create_input]
      inherits: role
`,
    };
    await expect(withCreateInputDrops(memoryReader(missingView), {})).rejects.toThrow(/requires view_type/);
    const notDatasource = {
      "types.yaml": `version: 1.0.0
types:
  - role:
      tags: [view_type]
      fields:
        - name:
            type: string
  - role_create:
      tags: [view_type, create_input]
      inherits: role
`,
    };
    await expect(withCreateInputDrops(memoryReader(notDatasource), {})).rejects.toThrow(/must inherit a datasource_type/);
  });

  it("keeps authored remove_fields when injecting create_input drops", async () => {
    const withRemove = {
      ...files,
      "types.yaml": `version: 1.0.0
types:
  - base:
      fields:
        - id:
            type: integer
            is_id: true
        - uuid:
            type: uuid
            default_value: NewId
        - created:
            type: datetime
            default_value: UtcNow
        - name:
            type: string
        - is_enabled:
            type: boolean
            default_value: true
  - role:
      tags: [datasource_type]
      inherits: base
  - role_create:
      tags: [view_type, create_input]
      inherits: role
      remove_fields: [created]
`,
    };
    const reader = await withCreateInputDrops(memoryReader(withRemove), {});
    const text = await reader.read("types.yaml");
    expect(text).toMatch(/created/);
    expect(text).toMatch(/uuid/);
  });

  it("fails when an engine create list needs a column the input does not have", async () => {
    const specFiles = {
      ...files,
      "types.yaml": `version: 1.0.0
types:
  - role:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
        - stamp:
            type: string
  - role_create:
      tags: [view_type, create_input]
      inherits: role
`,
      "datasource.yaml": `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types:
  - role:
      fields:
        - id:
            include_in_create: false
        - stamp:
            include_in_create: false
`,
      "datasource.sqlite.yaml": `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types:
  - role:
      fields:
        - id:
            include_in_create: false
        - stamp:
            include_in_create: true
`,
    };
    const nullable = {
      ...specFiles,
      "types.yaml": `version: 1.0.0
types:
  - role:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
        - stamp:
            type: string
            is_nullable: true
  - role_create:
      tags: [view_type, create_input]
      inherits: role
`,
    };
    const nullableSpec = await DeterministicParser(memoryReader(nullable)).parse({});
    await requireEngineCreateDefaults(
      memoryReader(nullable),
      {},
      nullableSpec.expandedTypes.find((type) => type.name === "role")!,
      nullableSpec.expandedTypes.find((type) => type.name === "role_create")!,
    );
    const spec = await DeterministicParser(memoryReader(specFiles)).parse({});
    const role = spec.expandedTypes.find((type) => type.name === "role")!;
    const view = spec.expandedTypes.find((type) => type.name === "role_create")!;
    await expect(requireEngineCreateDefaults(memoryReader(specFiles), {}, role, view)).rejects.toThrow(
      /sqlite create includes 'stamp'/,
    );
    const ghost = { ...role, name: "ghost" };
    await requireEngineCreateDefaults(memoryReader(files), {}, ghost, view);
    const valued = {
      ...specFiles,
      "types.yaml": `version: 1.0.0
types:
  - role:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
        - stamp:
            type: string
            default_value: now
  - role_create:
      tags: [view_type, create_input]
      inherits: role
`,
    };
    const valuedSpec = await DeterministicParser(memoryReader(valued)).parse({});
    await requireEngineCreateDefaults(
      memoryReader(valued),
      {},
      valuedSpec.expandedTypes.find((type) => type.name === "role")!,
      valuedSpec.expandedTypes.find((type) => type.name === "role_create")!,
    );
  });

  it("emits a flat RoleCreate view without id uuid or created", async () => {
    const types = await deterministic.generateTypes({
      dialect: "csharp",
      reader: memoryReader(files),
      settings: {},
    });
    const file = types.find((entry) => entry.filename.endsWith("RoleCreate.cs"));
    expect(file?.kind).toBe("content");
    if (file?.kind !== "content") throw new Error("missing RoleCreate");
    expect(file.contents).toContain("public class RoleCreate");
    expect(file.contents).toContain("public string Name");
    expect(file.contents).toContain("public bool IsEnabled");
    expect(file.contents).not.toContain("public long Id");
    expect(file.contents).not.toContain("Uuid");
    expect(file.contents).not.toContain("Created");
    expect(file.contents).not.toContain(": Role");
  });

  it("injects remove_fields so view generation drops those columns", async () => {
    const reader = await withCreateInputDrops(memoryReader(files), {});
    const text = await reader.read("types.yaml");
    expect(text).toMatch(/remove_fields:/);
    expect(text).toMatch(/id/);
    expect(text).toMatch(/uuid/);
    const spec = await DeterministicParser(reader).parse({});
    const view = spec.expandedTypes.find((type) => type.name === "role_create")!;
    expect(view.fields.map((field) => field.name)).toEqual(["name", "is_enabled"]);
  });
});
