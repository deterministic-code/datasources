import { describe, expect, it } from "vitest";
import { memoryReader } from "@deterministic-code/generators-common/deterministic-reader";
import { deterministic } from "./DeterministicProvider.ts";

const settings = { "backend.datasources": "sqlite" };

const request = (files: Record<string, string>, dialect: "csharp" | "typescript" | "rust" = "typescript") => ({
  dialect,
  reader: memoryReader(files),
  settings,
});

const names = (entries: { filename: string }[]): string[] => entries.map((entry) => entry.filename);

describe("generateServices", () => {
  it("skips custom_service and rejects unknown or mixed tags", async () => {
    const types = `version: 1.0.0
types:
  - contact:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - email:
            type: string
`;
    const custom = await deterministic.generateServices(
      request({
        "types.yaml": types,
        "services.yaml": `version: 1.0.0
services:
  - reports:
      tags: [custom_service]
      types: [contact]
`,
      }),
    );
    expect(names(custom).some((name) => name.includes("Report"))).toBe(false);
    await expect(
      deterministic.generateServices(
        request({
          "types.yaml": types,
          "services.yaml": `version: 1.0.0
services:
  - contacts:
      tags: [crud_service, custom_service]
      types: [contact]
`,
        }),
      ),
    ).rejects.toThrow(/both crud_service and custom_service/);
    await expect(
      deterministic.generateServices(
        request({
          "types.yaml": types,
          "services.yaml": `version: 1.0.0
services:
  - contacts:
      tags: [other]
      types: [contact]
`,
        }),
      ),
    ).rejects.toThrow(/no generator for tags/);
  });

  it("imports a view type from the view folder", async () => {
    const entries = await deterministic.generateServices(
      request({
        "types.yaml": `version: 1.0.0
types:
  - contact:
      tags: [view_type]
      fields:
        - id:
            type: integer
            is_id: true
        - email:
            type: string
`,
        "services.yaml": `version: 1.0.0
services:
  - contacts:
      tags: [crud_service]
      types: [contact]
      methods:
        - get_by_email:
            input: string
            output: contact[]
`,
      }),
    );
    const file = entries.find((entry) => entry.filename.endsWith("contactsService.ts"));
    expect(file?.kind).toBe("content");
    if (file?.kind !== "content") throw new Error("missing service");
    expect(file.contents).toContain("types/view");
    const csharp = await deterministic.generateServices(
      request(
        {
          "types.yaml": `version: 1.0.0
types:
  - contact:
      tags: [view_type]
      fields:
        - id:
            type: integer
            is_id: true
        - email:
            type: string
`,
          "services.yaml": `version: 1.0.0
services:
  - contacts:
      tags: [crud_service]
      types: [contact]
      methods:
        - get_by_email:
            input: string
            output: contact[]
`,
        },
        "csharp",
      ),
    );
    const cs = csharp.find((entry) => entry.filename.endsWith("ContactsService.cs"));
    expect(cs?.kind).toBe("content");
    if (cs?.kind !== "content") throw new Error("missing csharp service");
    expect(cs.contents).toContain("using Backend.Types.View");
  });

  it("rejects a missing bound type or the wrong type count", async () => {
    const types = `version: 1.0.0
types:
  - contact:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - email:
            type: string
`;
    await expect(
      deterministic.generateServices(
        request({
          "types.yaml": types,
          "services.yaml": `version: 1.0.0
services:
  - contacts:
      tags: [crud_service]
      types: [missing]
      methods:
        - get_by_email:
            input: string
            output: contact[]
`,
        }),
      ),
    ).rejects.toThrow(/unknown type 'missing'/);
    await expect(
      deterministic.generateServices(
        request({
          "types.yaml": types,
          "services.yaml": `version: 1.0.0
services:
  - contacts:
      tags: [crud_service]
      types: [contact, contact]
      methods:
        - get_by_email:
            input: string
            output: contact[]
`,
        }),
      ),
    ).rejects.toThrow(/exactly one bound type/);
  });

  it("ignores empty yaml and malformed method entries", async () => {
    const types = `version: 1.0.0
types:
  - contact:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - email:
            type: string
`;
    expect(names(await deterministic.generateServices(request({ "types.yaml": types })))).toEqual([]);
    expect(
      names(
        await deterministic.generateServices(
          request({
            "types.yaml": types,
            "services.yaml": "version: 1.0.0\n",
          }),
        ),
      ),
    ).toEqual([]);
    const rustEmpty = await deterministic.generateServices(request({ "types.yaml": types }, "rust"));
    expect(names(rustEmpty).some((name) => name.endsWith("mod.rs"))).toBe(true);
    const skipped = await deterministic.generateServices(
      request({
        "types.yaml": types,
        "services.yaml": `version: 1.0.0
services:
  - null
  - {}
  - contacts: null
  - contacts:
      tags: [crud_service]
      types: [contact]
      methods:
        - null
        - {}
        - get_by_email: null
        - get_by_email:
            input: string
            output: contact[]
`,
      }),
    );
    expect(names(skipped).some((name) => name.endsWith("contactsService.ts"))).toBe(true);
    expect(
      names(
        await deterministic.generateServices(
          request({
            "types.yaml": types,
            "services.yaml": "version: 1.0.0\nservices: {}\n",
          }),
        ),
      ),
    ).toEqual([]);
    await expect(
      deterministic.generateServices(
        request({
          "types.yaml": types,
          "services.yaml": `version: 1.0.0
services:
  - contacts:
      tags: email
      types: [contact]
`,
        }),
      ),
    ).rejects.toThrow(/no generator for tags/);
    await expect(
      deterministic.generateServices(
        request({
          "types.yaml": types,
          "services.yaml": `version: 1.0.0
services:
  - contacts:
      tags: [crud_service]
      types: [contact]
      methods:
        - get_by_email:
            input: 1
            output: true
`,
        }),
      ),
    ).rejects.toThrow(/expected input/);
  });

  it("maps native types on csharp and rust services", async () => {
    const files = {
      "types.yaml": `version: 1.0.0
types:
  - contact:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - guid:
            type: uuid
        - active:
            type: boolean
        - created:
            type: datetime
        - email:
            type: string
        - amount:
            type: biginteger
`,
      "services.yaml": `version: 1.0.0
services:
  - contacts:
      tags: [crud_service]
      types: [contact]
      methods:
        - get_by_guid:
            input: uuid
            output: contact[]
        - get_by_active:
            input: boolean
            output: contact[]
        - get_by_created:
            input: datetime
            output: contact[]
        - get_by_email:
            input: string
            output: contact[]
        - get_by_amount:
            input: biginteger
            output: contact[]
`,
    };
    const csharp = await deterministic.generateServices(request(files, "csharp"));
    const cs = csharp.find((entry) => entry.filename.endsWith("ContactsService.cs"));
    expect(cs?.kind).toBe("content");
    if (cs?.kind !== "content") throw new Error("missing csharp service");
    expect(cs.contents).toContain("Guid Guid");
    expect(cs.contents).toContain("bool Active");
    expect(cs.contents).toContain("DateTime Created");
    expect(cs.contents).toContain("long Amount");
    const rust = await deterministic.generateServices(request(files, "rust"));
    const rs = rust.find((entry) => entry.filename.endsWith("contactsService.rs"));
    expect(rs?.kind).toBe("content");
    if (rs?.kind !== "content") throw new Error("missing rust service");
    expect(rs.contents).toContain("guid: Uuid");
    expect(rs.contents).toContain("email: String");
    expect(rs.contents).toContain("amount: i64");
  });

  it("writes a rust services mod for kebab file names", async () => {
    const entries = await deterministic.generateServices({
      dialect: "rust",
      reader: memoryReader({
        "types.yaml": `version: 1.0.0
types:
  - contact:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - email:
            type: string
`,
        "services.yaml": `version: 1.0.0
services:
  - contacts:
      tags: [crud_service]
      types: [contact]
      methods:
        - get_by_email:
            input: string
            output: contact[]
`,
      }),
      settings: { "backend.datasources": "sqlite", "languages.rust.casing.file_names": "Kebab" },
    });
    expect(names(entries).some((name) => name.includes("contacts-service.rs"))).toBe(true);
    const modFile = entries.find((entry) => entry.filename.endsWith("mod.rs"));
    expect(modFile?.kind).toBe("content");
    if (modFile?.kind !== "content") throw new Error("missing rust mod");
    expect(modFile.contents).toContain("contacts-service.rs");
  });
});
