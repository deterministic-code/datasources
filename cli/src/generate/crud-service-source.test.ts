import assert from "node:assert/strict";
import { describe, it } from "vitest";
import type { Type, TypeField } from "@deterministic-code/deterministic-generators-common/parser";
import { crudMethod } from "./crud-method.ts";
import { crudMethodSource } from "./crud-service-source.ts";

const field = (name: string, extras: Partial<TypeField> = {}): TypeField => ({
  name,
  type: extras.type ?? "string",
  kind: "primitive",
  base: extras.base ?? extras.type ?? "string",
  isArray: false,
  isNullable: false,
  ...extras,
});

const contact = (): Type => ({
  name: "contact",
  tags: ["datasource_type"],
  kind: "inherit",
  inherits: "set",
  fields: [
    field("id", { type: "integer", isId: true }),
    field("email"),
    field("name"),
    field("last_name"),
    field("age", { type: "integer" }),
  ],
});

const pascal = (text: string): string =>
  text.split("_").map((part) => part[0]!.toUpperCase() + part.slice(1)).join("");

const source = (name: string, input: string, output: string, procedures = false): string =>
  crudMethodSource({
    lang: "csharp",
    parsed: crudMethod({ name, input, output }, contact()),
    bound: contact(),
    serviceName: "contacts",
    typeName: "Contact",
    methodName: pascal(name),
    convertFields: pascal,
    toNative: (type) => (type === "integer" ? "long" : type),
    procedures,
  });

describe("crudMethodSource statements", () => {
  it("maps create_input fields onto the bound type", () => {
    const text = crudMethodSource({
      lang: "csharp",
      parsed: crudMethod({ name: "create", input: "contact_create", output: "contact", createModel: "contact_create" }, contact()),
      bound: contact(),
      serviceName: "contacts",
      typeName: "Contact",
      methodName: "Create",
      convertFields: pascal,
      toNative: (type) => (type === "integer" ? "long" : type),
      procedures: false,
      createTypeName: "ContactCreate",
      createFields: ["email", "name"],
    });
    assert.match(text, /Task<Contact> Create\(ContactCreate input\)/);
    assert.match(text, /new Contact \{ Email = input.Email, Name = input.Name \}/);
    assert.match(text, /repository.Create\(item\)/);
    const ts = crudMethodSource({
      lang: "typescript",
      parsed: crudMethod({ name: "create", input: "contact_create", output: "contact", createModel: "contact_create" }, contact()),
      bound: contact(),
      serviceName: "contacts",
      typeName: "Contact",
      methodName: "create",
      convertFields: (field) => field,
      toNative: (type) => type,
      procedures: false,
      createTypeName: "ContactCreate",
      createFields: ["email", "name"],
    });
    assert.match(ts, /new Contact\(\)/);
    assert.match(ts, /this.repository.create\(item\)/);
    const rust = crudMethodSource({
      lang: "rust",
      parsed: crudMethod({ name: "create", input: "contact_create", output: "contact", createModel: "contact_create" }, contact()),
      bound: contact(),
      serviceName: "contacts",
      typeName: "Contact",
      methodName: "create",
      convertFields: (field) => field,
      toNative: (type) => type,
      procedures: false,
      createTypeName: "ContactCreate",
      createFields: ["email", "name"],
    });
    assert.match(rust, /Contact::default\(\)/);
    assert.match(rust, /self.repository.create\(item\).await/);
    const empty = {
      parsed: crudMethod({ name: "create", input: "contact_create", output: "contact", createModel: "contact_create" }, contact()),
      bound: contact(),
      serviceName: "contacts",
      typeName: "Contact",
      convertFields: pascal,
      toNative: (type: string) => type,
      procedures: false,
      createTypeName: "ContactCreate",
    } as const;
    assert.match(
      crudMethodSource({ ...empty, lang: "csharp", methodName: "Create" }),
      /new Contact\(\)/,
    );
    assert.match(
      crudMethodSource({ ...empty, lang: "typescript", methodName: "create", convertFields: (field) => field }),
      /new Contact\(\)/,
    );
    assert.match(
      crudMethodSource({ ...empty, lang: "rust", methodName: "create", convertFields: (field) => field }),
      /Contact::default\(\)/,
    );
    assert.match(
      crudMethodSource({ ...empty, lang: "typescript", methodName: "create", convertFields: (field) => field, createTypeName: undefined }),
      /input: Contact/,
    );
  });

  it("emits SelectStatement for get_by_id", () => {
    const text = source("get_by_id", "integer", "contact[]");
    assert.match(text, /new SelectStatement/);
    assert.match(text, /Where\("Id", eq, Datasources\.Value\.From\(Id\)\)/);
  });

  it("emits And and OrderBy.Desc", () => {
    const text = source(
      "get_by_name_and_last_name_order_by_name_desc",
      "string",
      "contact[]",
    );
    assert.match(text, /\.And\("LastName", eq, Datasources\.Value\.From\(LastName\)\)/);
    assert.match(text, /OrderBy\.Desc\("Name"\)/);
  });

  it("emits UpdateStatement for update_by_email", () => {
    const text = source("update_by_email", "string", "contact");
    assert.match(text, /new UpdateStatement/);
    assert.match(text, /Where\("Email", eq/);
    assert.match(text, /ReadSingle\(/);
    assert.doesNotMatch(text, /new Parameter\("Email"/);
  });

  it("emits Aggregate.Count and ExecuteStoredProcedureStatement", () => {
    const count = source("get_count_by_greater_than_age", "integer", "integer");
    assert.match(count, /Aggregate\.Count\("\*"\)/);
    const proc = source("get_by_id", "integer", "contact[]", true);
    assert.match(proc, /new ExecuteStoredProcedureStatement\("contacts_get_by_id"/);
    const update = source("update_by", "contact", "contact", true);
    assert.match(update, /ExecuteStoredProcedureStatement\("contacts_update_by"/);
    assert.match(update, /return new Response\(Value\.Null\.Instance, 0\)/);
    const byEmail = source("update_by_email", "string", "contact", true);
    assert.match(byEmail, /return new Response\(Value\.Null\.Instance, 0\)/);
  });

  it("emits typescript and rust procedure writes and projections", () => {
    const ts = (name: string, input: string, output: string, procedures = false): string =>
      crudMethodSource({
        lang: "typescript",
        parsed: crudMethod({ name, input, output }, contact()),
        bound: contact(),
        serviceName: "contacts",
        typeName: "Contact",
        methodName: name,
        convertFields: (field) => field,
        toNative: (type) => (type === "integer" ? "number" : type),
        procedures,
      });
    const rust = (name: string, input: string, output: string, procedures = false): string =>
      crudMethodSource({
        lang: "rust",
        parsed: crudMethod({ name, input, output }, contact()),
        bound: contact(),
        serviceName: "contacts",
        typeName: "Contact",
        methodName: name,
        convertFields: (field) => field,
        toNative: (type) => (type === "integer" ? "i32" : type === "string" ? "String" : type),
        procedures,
      });
    assert.match(ts("update_by", "contact", "contact", true), /return new Response\(null, 0\)/);
    assert.match(ts("update_by_email", "string", "contact", true), /return new Response\(null, 0\)/);
    assert.match(ts("get_name_by_id", "integer", "string[]"), /rows.push\(row.name\)/);
    assert.match(ts("get_single_name_by_id", "integer", "string"), /return row\?\.name/);
    assert.match(rust("update_by", "contact", "contact", true), /Ok\(Response::new\(Value::Null, 0, None\)\)/);
    assert.match(rust("update_by_email", "string", "contact", true), /Ok\(Response::new\(Value::Null, 0, None\)\)/);
    assert.match(rust("get_name_by_id", "integer", "string[]"), /row.name/);
    assert.match(rust("get_single_name_by_id", "integer", "string"), /row.name/);
    assert.match(rust("delete_by", "contact", "contact"), /delete\(item.clone\(\), None, None\)/);
    assert.match(ts("delete_by", "contact", "contact"), /this.repository.delete\(item\)/);
    assert.match(ts("delete_by_email", "string", "contact"), /new DeleteStatement/);
  });

  it("emits rust aggregates and procedure updates for an id-only type", () => {
    const token: Type = {
      name: "token",
      tags: ["datasource_type"],
      kind: "inherit",
      inherits: "set",
      fields: [field("id", { type: "integer", isId: true })],
    };
    const rustCount = crudMethodSource({
      lang: "rust",
      parsed: crudMethod({ name: "get_count_by_id", input: "integer", output: "integer" }, token),
      bound: token,
      serviceName: "tokens",
      typeName: "Token",
      methodName: "get_count_by_id",
      convertFields: (name) => name,
      toNative: (type) => (type === "integer" ? "i32" : type),
      procedures: false,
    });
    assert.match(rustCount, /Aggregate::count/);
    assert.match(rustCount, /let field_refs: Vec<&str>/);
    const proc = crudMethodSource({
      lang: "csharp",
      parsed: crudMethod({ name: "update_by", input: "token", output: "token" }, token),
      bound: token,
      serviceName: "tokens",
      typeName: "Token",
      methodName: "UpdateBy",
      convertFields: pascal,
      toNative: (type) => (type === "integer" ? "long" : type),
      procedures: true,
    });
    assert.match(proc, /ExecuteStoredProcedureStatement\("tokens_update_by"/);
  });

  it("emits optimistic concurrency on item-keyed update and delete", () => {
    const account = (): Type => ({
      name: "account",
      tags: ["datasource_type"],
      kind: "inherit",
      inherits: "set",
      fields: [
        field("id", { type: "integer", isId: true }),
        field("version", { type: "integer" }),
        field("name"),
      ],
    });
    const token = { property: "Version", increment: true, ids: ["Id"] };
    const csharp = (name: string, input: string, output: string, occ = token) =>
      crudMethodSource({
        lang: "csharp",
        parsed: crudMethod({ name, input, output }, account()),
        bound: account(),
        serviceName: "accounts",
        typeName: "Account",
        methodName: pascal(name),
        convertFields: pascal,
        toNative: (type) => (type === "integer" ? "long" : type),
        procedures: false,
        optimisticConcurrency: occ,
      });
    const ts = (name: string, input: string, output: string, occ = { property: "version", increment: true, ids: ["id"] }) =>
      crudMethodSource({
        lang: "typescript",
        parsed: crudMethod({ name, input, output }, account()),
        bound: account(),
        serviceName: "accounts",
        typeName: "Account",
        methodName: name,
        convertFields: (field) => field,
        toNative: (type) => (type === "integer" ? "number" : type),
        procedures: false,
        optimisticConcurrency: occ,
      });
    const rust = (name: string, input: string, output: string, occ = { property: "version", increment: true, ids: ["id"] }) =>
      crudMethodSource({
        lang: "rust",
        parsed: crudMethod({ name, input, output }, account()),
        bound: account(),
        serviceName: "accounts",
        typeName: "Account",
        methodName: name,
        convertFields: (field) => field,
        toNative: (type) => (type === "integer" ? "i32" : type === "string" ? "String" : type),
        procedures: false,
        optimisticConcurrency: occ,
      });
    const update = csharp("update_by", "account", "account");
    assert.match(update, /item.Version \+= 1/);
    assert.match(update, /Where\("Id", eq, Datasources\.Value\.From\(item.Id\)\)/);
    assert.match(update, /\.And\("Version", eq, Datasources\.Value\.From\(expected\)\)/);
    assert.match(update, /RowsAffected == 1/);
    const remove = csharp("delete_by", "account", "account");
    assert.match(remove, /Where\("Id", eq, Datasources\.Value\.From\(item.Id\)\)/);
    assert.match(remove, /\.And\("Version", eq, Datasources\.Value\.From\(item.Version\)\)/);
    assert.doesNotMatch(remove, /item.Version \+= 1/);
    const byName = csharp("delete_by_name", "string", "account");
    assert.doesNotMatch(byName, /expected/);
    assert.match(byName, /new DeleteStatement/);
    const stamp = { property: "Version", increment: false, ids: ["Id"] };
    const stampFields = { property: "version", increment: false, ids: ["id"] };
    assert.doesNotMatch(csharp("update_by", "account", "account", stamp), /item.Version \+= 1/);
    assert.match(csharp("update_by", "account", "account", stamp), /var expected = item.Version/);
    assert.doesNotMatch(ts("update_by", "account", "account", stampFields), /Number\(expected\) \+ 1/);
    assert.match(ts("update_by", "account", "account", stampFields), /const expected = item.version/);
    assert.doesNotMatch(rust("update_by", "account", "account", stampFields), /item.version \+= 1/);
    assert.match(rust("update_by", "account", "account", stampFields), /let expected = item.version.clone\(\)/);
    assert.match(ts("update_by", "account", "account"), /item.version = Number\(expected\) \+ 1/);
    assert.match(ts("update_by", "account", "account"), /\.and\("version", eq, expected\)/);
    assert.match(ts("delete_by", "account", "account"), /DatasourceError/);
    assert.match(rust("update_by", "account", "account"), /mut item: Account/);
    assert.match(rust("update_by", "account", "account"), /item.version \+= 1/);
    assert.match(rust("update_by", "account", "account"), /rows_affected != 1/);
    assert.match(rust("delete_by", "account", "account"), /item.version.clone\(\)/);
    assert.match(update, /CRUDWriteOptions \{ RequireOneRow = true \}/);
    assert.match(remove, /CRUDWriteOptions \{ RequireOneRow = true \}/);
    assert.doesNotMatch(byName, /RequireOneRow/);
    assert.match(update, /Update affected/);
    assert.match(remove, /Delete affected/);
    assert.match(ts("update_by", "account", "account"), /requireOneRow: true/);
    assert.match(ts("update_by", "account", "account"), /Update affected/);
    assert.match(ts("delete_by", "account", "account"), /Delete affected/);
    assert.match(rust("update_by", "account", "account"), /CRUDWriteOptions \{ require_one_row: true \}/);
    assert.match(rust("update_by", "account", "account"), /Update affected/);
    assert.match(rust("delete_by", "account", "account"), /Delete affected/);
    assert.match(
      crudMethodSource({
        lang: "csharp",
        parsed: crudMethod({ name: "update_by", input: "account", output: "account" }, account()),
        bound: account(),
        serviceName: "accounts",
        typeName: "Account",
        methodName: "UpdateBy",
        convertFields: pascal,
        toNative: (type) => (type === "integer" ? "long" : type),
        procedures: false,
      }),
      /return await repository.Update\(item\);/,
    );
    assert.doesNotMatch(
      crudMethodSource({
        lang: "csharp",
        parsed: crudMethod({ name: "update_by", input: "account", output: "account" }, account()),
        bound: account(),
        serviceName: "accounts",
        typeName: "Account",
        methodName: "UpdateBy",
        convertFields: pascal,
        toNative: (type) => (type === "integer" ? "long" : type),
        procedures: false,
      }),
      /expected/,
    );
    const proc = crudMethodSource({
      lang: "csharp",
      parsed: crudMethod({ name: "update_by", input: "account", output: "account" }, account()),
      bound: account(),
      serviceName: "accounts",
      typeName: "Account",
      methodName: "UpdateBy",
      convertFields: pascal,
      toNative: (type) => (type === "integer" ? "long" : type),
      procedures: true,
      optimisticConcurrency: token,
    });
    assert.match(proc, /ExecuteStoredProcedureStatement\("accounts_update_by"/);
    assert.match(proc, /return new Response\(Value\.Null\.Instance, 0\)/);
    assert.doesNotMatch(proc, /repository.Update/);
    const membership = (): Type => ({
      name: "membership",
      tags: ["datasource_type"],
      kind: "inherit",
      ids: ["tenant_id", "id"],
      fields: [
        field("tenant_id", { type: "integer" }),
        field("id", { type: "integer", isId: true }),
        field("version", { type: "integer" }),
        field("name"),
      ],
    });
    const composite = crudMethodSource({
      lang: "csharp",
      parsed: crudMethod({ name: "update_by", input: "membership", output: "membership" }, membership()),
      bound: membership(),
      serviceName: "memberships",
      typeName: "Membership",
      methodName: "UpdateBy",
      convertFields: pascal,
      toNative: (type) => (type === "integer" ? "long" : type),
      procedures: false,
      optimisticConcurrency: { property: "Version", increment: true, ids: ["TenantId", "Id"] },
    });
    assert.match(composite, /Where\("TenantId", eq, Datasources\.Value\.From\(item.TenantId\)\)/);
    assert.match(composite, /\.And\("Id", eq, Datasources\.Value\.From\(item.Id\)\)/);
    assert.match(composite, /\.And\("Version", eq, Datasources\.Value\.From\(expected\)\)/);
  });
});
