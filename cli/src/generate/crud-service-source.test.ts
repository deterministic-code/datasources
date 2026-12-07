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
    assert.match(rust("delete_by", "contact", "contact"), /delete\(item.clone\(\), None\)/);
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
});
