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
  it("rejects a service name declared twice", async () => {
    await expect(
      deterministic.generateServices(
        request({
          "types.yaml": "version: 1.0.0\ntypes: []\n",
          "services.yaml": `version: 1.0.0
services:
  - games:
      tags: [crud_service]
      types: [game]
  - games:
      tags: [crud_service]
      types: [game]
`,
        }),
      ),
    ).rejects.toThrow(/duplicate service 'games'/);
  });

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
  - skipped: null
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

  it("emits create mapped from a create_input view", async () => {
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
        - name:
            type: string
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
`,
      "services.yaml": `version: 1.0.0
services:
  - roles:
      tags: [crud_service]
      types: [role]
      methods:
        - create:
            input: role_create
            output: role
            options:
              - name: create_model
                value: role_create
        - get_by_name:
            input: string
            output: role[]
`,
    };
    const ts = await deterministic.generateServices(request(files));
    const file = ts.find((entry) => entry.filename.endsWith("rolesService.ts"));
    expect(file?.kind).toBe("content");
    if (file?.kind !== "content") throw new Error("missing service");
    expect(file.contents).toContain("types/view");
    expect(file.contents).toContain("RoleCreate");
    expect(file.contents).toContain("async create(input: RoleCreate)");
    expect(file.contents).toContain("item.name = input.name");
    expect(file.contents).not.toContain("item.uuid");
    const csharp = await deterministic.generateServices(request(files, "csharp"));
    const cs = csharp.find((entry) => entry.filename.endsWith("RolesService.cs"));
    expect(cs?.kind).toBe("content");
    if (cs?.kind !== "content") throw new Error("missing csharp service");
    expect(cs.contents).toContain("using Backend.Types.View");
    expect(cs.contents).toContain("Task<Role> Create(RoleCreate input)");
    expect(cs.contents).toContain("Name = input.Name");
    const rust = await deterministic.generateServices(request(files, "rust"));
    const rs = rust.find((entry) => entry.filename.endsWith("rolesService.rs"));
    expect(rs?.kind).toBe("content");
    if (rs?.kind !== "content") throw new Error("missing rust service");
    expect(rs.contents).toContain("use super::super::RoleCreate");
    expect(rs.contents).toContain("pub async fn create(&self, input: RoleCreate)");
  });

  it("does not assign a create_input field dropped by remove_fields", async () => {
    const files = {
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
        - notes:
            type: string
  - role_create:
      tags: [view_type, create_input]
      inherits: role
      remove_fields:
        - id
        - notes
`,
      "datasource.yaml": `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
`,
      "services.yaml": `version: 1.0.0
services:
  - roles:
      tags: [crud_service]
      types: [role]
      methods:
        - create:
            input: role_create
            output: role
            options:
              - name: create_model
                value: role_create
`,
    };
    const ts = await deterministic.generateServices(request(files));
    const file = ts.find((entry) => entry.filename.endsWith("rolesService.ts"));
    expect(file?.kind).toBe("content");
    if (file?.kind !== "content") throw new Error("missing service");
    expect(file.contents).toContain("item.name = input.name");
    expect(file.contents).not.toContain("item.notes");
  });

  it("rejects a create_model that is not a create_input for the bound type", async () => {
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
  - note:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - title:
            type: string
  - note_create:
      tags: [view_type, create_input]
      inherits: note
`;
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
        - create:
            input: contact
            output: contact
`,
        }),
      ),
    ).rejects.toThrow(/create needs option create_model/);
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
        - create:
            input: missing
            output: contact
            options:
              - name: create_model
                value: missing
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
      types: [contact]
      methods:
        - create:
            input: contact
            output: contact
            options:
              - name: create_model
                value: contact
`,
        }),
      ),
    ).rejects.toThrow(/is not create_input/);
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
        - create:
            input: note_create
            output: contact
            options:
              - name: create_model
                value: note_create
`,
        }),
      ),
    ).rejects.toThrow(/must inherit contact/);
  });

  it("rejects create_model on a get method", async () => {
    await expect(
      deterministic.generateServices(
        request({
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
  - contact_create:
      tags: [view_type, create_input]
      inherits: contact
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
            options:
              - name: create_model
                value: contact_create
`,
        }),
      ),
    ).rejects.toThrow(/create_model is only for create/);
    await expect(
      deterministic.generateServices(
        request({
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
  - contact_create:
      tags: [view_type, create_input]
      inherits: contact
`,
          "services.yaml": `version: 1.0.0
services:
  - contacts:
      tags: [crud_service]
      types: [contact]
      methods:
        - create:
            input: contact_create
            output: contact
            create_model:
              type: contact_create
`,
        }),
      ),
    ).rejects.toThrow(/create_model is an option/);
  });

  it("emits optimistic concurrency on item-keyed service methods", async () => {
    const occ = `            options:
              - name: optimistic_concurrency
                value: version
`;
    const files = {
      "types.yaml": `version: 1.0.0
types:
  - account:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - version:
            type: integer
        - name:
            type: string
`,
      "services.yaml": `version: 1.0.0
services:
  - accounts:
      tags: [crud_service]
      types: [account]
      methods:
        - update_by:
            input: account
            output: account
${occ}        - delete_by:
            input: account
            output: account
${occ}        - delete_by_name:
            input: string
            output: account
`,
    };
    const csharp = await deterministic.generateServices(request(files, "csharp"));
    const cs = csharp.find((entry) => entry.filename.endsWith("AccountsService.cs"));
    expect(cs?.kind).toBe("content");
    if (cs?.kind !== "content") throw new Error("missing csharp service");
    expect(cs.contents).toContain("item.Version += 1");
    expect(cs.contents).toContain('.And("Version", eq, Datasources.Value.From(expected))');
    expect(cs.contents).toContain("RowsAffected == 1");
    expect(cs.contents).toContain("Delete affected");
    expect(cs.contents).toContain("new DeleteStatement");
    expect(cs.contents).not.toMatch(/DeleteByName[\s\S]*expected/);
    const ts = await deterministic.generateServices(request(files));
    const tsFile = ts.find((entry) => entry.filename.endsWith("accountsService.ts"));
    expect(tsFile?.kind).toBe("content");
    if (tsFile?.kind !== "content") throw new Error("missing typescript service");
    expect(tsFile.contents).toContain("DatasourceError");
    expect(tsFile.contents).toContain("item.version = Number(expected) + 1");
    expect(tsFile.contents).toContain('.and("version", eq, expected)');
    const rust = await deterministic.generateServices(request(files, "rust"));
    const rs = rust.find((entry) => entry.filename.endsWith("accountsService.rs"));
    expect(rs?.kind).toBe("content");
    if (rs?.kind !== "content") throw new Error("missing rust service");
    expect(rs.contents).toContain("item.version += 1");
    expect(rs.contents).toContain("rows_affected != 1");
    expect(rs.contents).toContain("DatasourceError");
    const stamp = {
      ...files,
      "types.yaml": `version: 1.0.0
types:
  - account:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - version:
            type: binary
        - name:
            type: string
`,
    };
    const stampCs = await deterministic.generateServices(request(stamp, "csharp"));
    const stampFile = stampCs.find((entry) => entry.filename.endsWith("AccountsService.cs"));
    expect(stampFile?.kind).toBe("content");
    if (stampFile?.kind !== "content") throw new Error("missing stamp service");
    expect(stampFile.contents).toContain("var expected = item.Version");
    expect(stampFile.contents).not.toContain("item.Version += 1");
    const skipped = {
      ...files,
      "services.yaml": `version: 1.0.0
services:
  - accounts:
      tags: [crud_service]
      types: [account]
      methods:
        - update_by:
            input: account
            output: account
            options:
              - name: other
                value: version
        - delete_by:
            input: account
            output: account
        - delete_by_name:
            input: string
            output: account
`,
    };
    const skippedCs = await deterministic.generateServices(request(skipped, "csharp"));
    const skippedFile = skippedCs.find((entry) => entry.filename.endsWith("AccountsService.cs"));
    expect(skippedFile?.kind).toBe("content");
    if (skippedFile?.kind !== "content") throw new Error("missing skipped service");
    expect(skippedFile.contents).toContain("return await repository.Update(item);");
    expect(skippedFile.contents).not.toContain("expected");
    const membership = {
      "types.yaml": `version: 1.0.0
types:
  - membership:
      tags: [datasource_type]
      ids: [tenant_id, id]
      fields:
        - tenant_id:
            type: integer
        - id:
            type: integer
            is_id: true
        - version:
            type: integer
        - name:
            type: string
`,
      "services.yaml": `version: 1.0.0
services:
  - memberships:
      tags: [crud_service]
      types: [membership]
      methods:
        - update_by:
            input: membership
            output: membership
${occ}`,
    };
    const membershipCs = await deterministic.generateServices(request(membership, "csharp"));
    const membershipFile = membershipCs.find((entry) => entry.filename.endsWith("MembershipsService.cs"));
    expect(membershipFile?.kind).toBe("content");
    if (membershipFile?.kind !== "content") throw new Error("missing membership service");
    expect(membershipFile.contents).toContain('Where("TenantId", eq, Datasources.Value.From(item.TenantId))');
    expect(membershipFile.contents).toContain('.And("Id", eq, Datasources.Value.From(item.Id))');
    expect(membershipFile.contents).toContain('.And("Version", eq, Datasources.Value.From(expected))');
    const proc = {
      ...files,
      "settings.yaml": "datasource.use_stored_procedures: true\n",
    };
    const procCs = await deterministic.generateServices({
      dialect: "csharp",
      reader: memoryReader(proc),
      settings: { "backend.datasources": "sqlite", "datasource.use_stored_procedures": "true" },
    });
    const procFile = procCs.find((entry) => entry.filename.endsWith("AccountsService.cs"));
    expect(procFile?.kind).toBe("content");
    if (procFile?.kind !== "content") throw new Error("missing procedure service");
    expect(procFile.contents).toContain('ExecuteStoredProcedureStatement("accounts_update_by"');
    expect(procFile.contents).not.toContain("item.Version += 1");
    await expect(
      deterministic.generateServices(
        request({
          ...files,
          "services.yaml": `version: 1.0.0
services:
  - accounts:
      tags: [crud_service]
      types: [account]
      methods:
        - update_by:
            input: account
            output: account
            options:
              - name: optimistic_concurrency
                value: missing
`,
        }),
      ),
    ).rejects.toThrow(/field 'missing' missing on account/);
    await expect(
      deterministic.generateServices(
        request({
          ...files,
          "services.yaml": `version: 1.0.0
services:
  - accounts:
      tags: [crud_service]
      types: [account]
      methods:
        - update_by:
            input: account
            output: account
            options: {}
`,
        }),
      ),
    ).rejects.toThrow(/options must be a list of \{ name, value \}/);
    await expect(
      deterministic.generateServices(
        request({
          ...files,
          "services.yaml": `version: 1.0.0
services:
  - accounts:
      tags: [crud_service]
      types: [account]
      methods:
        - update_by:
            input: account
            output: account
            options:
              - null
`,
        }),
      ),
    ).rejects.toThrow(/options must be a list of \{ name, value \}/);
    await expect(
      deterministic.generateServices(
        request({
          ...files,
          "services.yaml": `version: 1.0.0
services:
  - accounts:
      tags: [crud_service]
      types: [account]
      methods:
        - update_by:
            input: account
            output: account
            options:
              - name: 1
                value: version
`,
        }),
      ),
    ).rejects.toThrow(/options must be a list of \{ name, value \}/);
    await expect(
      deterministic.generateServices(
        request({
          ...files,
          "services.yaml": `version: 1.0.0
services:
  - accounts:
      tags: [crud_service]
      types: [account]
      methods:
        - delete_by_name:
            input: string
            output: account
            options:
              - name: optimistic_concurrency
                value: version
`,
        }),
      ),
    ).rejects.toThrow(/optimistic_concurrency is only for update_by and delete_by/);
    await expect(
      deterministic.generateServices(
        request({
          ...files,
          "services.yaml": `version: 1.0.0
services:
  - accounts:
      tags: [crud_service]
      types: [account]
      methods:
        - update_by:
            input: account
            output: account
            options:
              - name: optimistic_concurrency
                value: version
              - name: optimistic_concurrency
                value: name
`,
        }),
      ),
    ).rejects.toThrow(/duplicate option 'optimistic_concurrency'/);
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

  it("selects repository read columns, not view extract fields", async () => {
    const files = {
      "types.yaml": `version: 1.0.0
types:
  - gender:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
  - contact_base:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
        - gender_type_id:
            references: gender.id
  - contact:
      tags: [view_type]
      inherits: contact_base
      union:
        - gender
      extract:
        - gender.name
      mapping:
        gender.name: gender_type_name
      remove_fields:
        - gender_type_id
`,
      "datasource.yaml": `version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types: []
`,
      "services.yaml": `version: 1.0.0
services:
  - contacts:
      tags: [crud_service]
      types: [contact]
      methods:
        - get_by_name:
            input: string
            output: contact[]
`,
    };
    const ts = await deterministic.generateServices(request(files));
    const tsFile = ts.find((entry) => entry.filename.endsWith("contactsService.ts"));
    expect(tsFile?.kind).toBe("content");
    if (tsFile?.kind !== "content") throw new Error("missing typescript service");
    expect(tsFile.contents).toContain("gender_type_id");
    expect(tsFile.contents).not.toContain("gender_type_name");
    const csharp = await deterministic.generateServices(request(files, "csharp"));
    const cs = csharp.find((entry) => entry.filename.endsWith("ContactsService.cs"));
    expect(cs?.kind).toBe("content");
    if (cs?.kind !== "content") throw new Error("missing csharp service");
    expect(cs.contents).toContain("GenderTypeId");
    expect(cs.contents).not.toContain("GenderTypeName");
    const rust = await deterministic.generateServices(request(files, "rust"));
    const rs = rust.find((entry) => entry.filename.endsWith("contactsService.rs"));
    expect(rs?.kind).toBe("content");
    if (rs?.kind !== "content") throw new Error("missing rust service");
    expect(rs.contents).toContain("gender_type_id");
    expect(rs.contents).not.toContain("gender_type_name");
  });

  it("names the bound type the same way the type generator does", async () => {
    const files = {
      "types.yaml": `version: 1.0.0
types:
  - game_reviews:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - game_id:
            type: biginteger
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
  - game_reviews:
      tags: [crud_service]
      types: [game_reviews]
      methods:
        - get_by_game_id:
            input: biginteger
            output: game_reviews[]
  - contacts:
      tags: [crud_service]
      types: [contact]
      methods:
        - get_by_email:
            input: string
            output: contact[]
`,
    };
    const rust = await deterministic.generateServices(request(files, "rust"));
    const rs = rust.find((entry) => entry.filename.endsWith("gameReviewsService.rs"));
    expect(rs?.kind).toBe("content");
    if (rs?.kind !== "content") throw new Error("missing rust service");
    expect(rs.contents).toContain("use super::super::GameReview;");
    expect(rs.contents).not.toContain("use super::super::GameReviews;");
    expect(rs.contents).toContain("ICRUDRepository<GameReview>");
    expect(rs.contents).toContain('table: "GameReview"');
    const contactRs = rust.find((entry) => entry.filename.endsWith("contactsService.rs"));
    expect(contactRs?.kind).toBe("content");
    if (contactRs?.kind !== "content") throw new Error("missing rust contact service");
    expect(contactRs.contents).toContain("use super::super::Contact;");
    const csharp = await deterministic.generateServices(request(files, "csharp"));
    const cs = csharp.find((entry) => entry.filename.endsWith("GameReviewsService.cs"));
    expect(cs?.kind).toBe("content");
    if (cs?.kind !== "content") throw new Error("missing csharp service");
    expect(cs.contents).toContain("ICRUDRepository<GameReview>");
    expect(cs.contents).toContain('Table = "GameReview"');
    expect(cs.contents).not.toContain("ICRUDRepository<GameReviews>");
    const contactCs = csharp.find((entry) => entry.filename.endsWith("ContactsService.cs"));
    expect(contactCs?.kind).toBe("content");
    if (contactCs?.kind !== "content") throw new Error("missing csharp contact service");
    expect(contactCs.contents).toContain("ICRUDRepository<Contact>");
    const ts = await deterministic.generateServices(request(files));
    const tsFile = ts.find((entry) => entry.filename.endsWith("gameReviewsService.ts"));
    expect(tsFile?.kind).toBe("content");
    if (tsFile?.kind !== "content") throw new Error("missing typescript service");
    expect(tsFile.contents).toContain("import { GameReview } from");
    expect(tsFile.contents).toContain("gameReview");
    expect(tsFile.contents).not.toContain("import { GameReviews }");
    expect(tsFile.contents).toContain('table: "GameReview"');
    const contactTs = ts.find((entry) => entry.filename.endsWith("contactsService.ts"));
    expect(contactTs?.kind).toBe("content");
    if (contactTs?.kind !== "content") throw new Error("missing typescript contact service");
    expect(contactTs.contents).toContain("import { Contact } from");
  });
});
