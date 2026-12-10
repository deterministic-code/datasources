import { describe, expect, it } from "vitest";
import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { DeterministicParser } from "@deterministic-code/deterministic-generators-common/parser";
import { deterministic } from "./DeterministicProvider.ts";
import { planRepositories } from "./RepositoryPlan.ts";
import { createInputBound, createInputColumns, requireEngineCreateDefaults, tableOf } from "./createInput.ts";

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

const boundOf = async (yaml: string) => {
  const spec = await DeterministicParser(memoryReader({ "types.yaml": yaml })).parse({});
  const view = spec.types.find((type) => type.name === "role_create")!;
  return createInputBound(spec, view);
};

describe("create_input columns", () => {
  it("omits identity and include_in_create false columns", async () => {
    const spec = await DeterministicParser(memoryReader(files)).parse({});
    const role = spec.expandedTypes.find((type) => type.name === "role")!;
    expect(createInputColumns(role, tableOf(spec, role)).map((field) => field.name)).toEqual(["name", "is_enabled"]);
  });

  it("does not overlay the datasource repository with the create_input view", async () => {
    const spec = await DeterministicParser(memoryReader(files)).parse({});
    const names = planRepositories(spec, "csharp", {}).map((model) => model.specName);
    expect(names).toEqual(["role"]);
  });

  it("rejects a create_input with no inherit or an unknown parent", async () => {
    await expect(
      boundOf(`version: 1.0.0
types:
  - role_create:
      tags: [view_type, create_input]
      fields:
        - name:
            type: string
`),
    ).rejects.toThrow(/must inherit a datasource_type/);
    await expect(
      boundOf(`version: 1.0.0
types:
  - role_create:
      tags: [view_type, create_input]
      inherits: missing
`),
    ).rejects.toThrow(/unknown inherit 'missing'/);
  });

  it("rejects a create_input that is not a view over a datasource type", async () => {
    await expect(
      boundOf(`version: 1.0.0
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
`),
    ).rejects.toThrow(/requires view_type/);
    await expect(
      boundOf(`version: 1.0.0
types:
  - role:
      tags: [view_type]
      fields:
        - name:
            type: string
  - role_create:
      tags: [view_type, create_input]
      inherits: role
`),
    ).rejects.toThrow(/must inherit a datasource_type/);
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

  it("emits a flat RoleCreate view from authored remove_fields", async () => {
    const types = await deterministic.generateTypes({
      dialect: "csharp",
      reader: memoryReader({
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
      remove_fields:
        - id
        - uuid
        - created
`,
      }),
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

  it("keeps inherited columns when include_in_create is false", async () => {
    const types = await deterministic.generateTypes({
      dialect: "csharp",
      reader: memoryReader(files),
      settings: {},
    });
    const file = types.find((entry) => entry.filename.endsWith("RoleCreate.cs"));
    expect(file?.kind).toBe("content");
    if (file?.kind !== "content") throw new Error("missing RoleCreate");
    expect(file.contents).toContain("public class RoleCreate : Backend.Types.Datasource.Role");
  });
});
