import assert from "node:assert/strict";
import { describe, it } from "vitest";
import type { Type, TypeField } from "@deterministic-code/deterministic-generators-common/parser";
import {
  crudConvention,
  crudMethod,
  paramsOf,
  selectFieldsOf,
  setFieldsOf,
} from "./crud-method.ts";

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
    field("guid", { type: "uuid" }),
    field("name"),
    field("last_name"),
    field("email"),
    field("username"),
    field("age", { type: "integer" }),
  ],
});

const method = (name: string, input: string, output: string) => ({
  name,
  input,
  output,
});

describe("crudMethod get", () => {
  it("maps get_by_id to identity equality", () => {
    const parsed = crudMethod(method("get_by_id", "integer", "contact[]"), contact());
    assert.equal(parsed.verb, "get");
    assert.deepEqual(parsed.predicate, [{ field: "id", type: "integer", op: "eq" }]);
    assert.equal(parsed.single, false);
  });

  it("injects id when the bound type inherits set without an id field", () => {
    const bound: Type = {
      name: "token",
      tags: ["datasource_type"],
      kind: "inherit",
      inherits: "set",
      fields: [field("email")],
    };
    const parsed = crudMethod(method("get_by_id", "integer", "token[]"), bound);
    assert.deepEqual(parsed.predicate, [{ field: "id", type: "integer", op: "eq" }]);
  });

  it("maps a string identity get_by_id", () => {
    const bound: Type = {
      name: "legacy_contact",
      tags: ["datasource_type"],
      kind: "inherit",
      fields: [field("key", { type: "string", isId: true }), field("email")],
    };
    const parsed = crudMethod(method("get_by_id", "string", "legacy_contact[]"), bound);
    assert.deepEqual(parsed.predicate, [{ field: "key", type: "string", op: "eq" }]);
  });

  it("maps composite identity get_by_id", () => {
    const bound: Type = {
      name: "membership",
      tags: ["datasource_type"],
      kind: "inherit",
      ids: ["tenant_id", "id"],
      fields: [field("tenant_id", { type: "integer" }), field("id", { type: "integer", isId: true }), field("name")],
    };
    const parsed = crudMethod(method("get_by_id", "integer", "membership[]"), bound);
    assert.deepEqual(
      parsed.predicate.map((atom) => atom.field),
      ["tenant_id", "id"],
    );
  });

  it("maps get_single_by_guid", () => {
    const parsed = crudMethod(method("get_single_by_guid", "uuid", "contact"), contact());
    assert.equal(parsed.single, true);
    assert.deepEqual(parsed.predicate, [{ field: "guid", type: "uuid", op: "eq" }]);
  });

  it("maps get_by_name_and_last_name_order_by_name_desc", () => {
    const parsed = crudMethod(
      method("get_by_name_and_last_name_order_by_name_desc", "string", "contact[]"),
      contact(),
    );
    assert.deepEqual(
      parsed.predicate.map((atom) => atom.field),
      ["name", "last_name"],
    );
    assert.deepEqual(parsed.orderBy, [{ field: "name", direction: "desc" }]);
  });

  it("maps get_by_greater_than_age", () => {
    const parsed = crudMethod(method("get_by_greater_than_age", "integer", "contact[]"), contact());
    assert.deepEqual(parsed.predicate, [{ field: "age", type: "integer", op: "gt" }]);
  });

  it("maps get_username_by_id", () => {
    const parsed = crudMethod(method("get_username_by_id", "integer", "string[]"), contact());
    assert.equal(parsed.projection, "username");
    assert.deepEqual(parsed.predicate, [{ field: "id", type: "integer", op: "eq" }]);
  });
});

describe("crudMethod update and delete", () => {
  it("maps update_by_email", () => {
    const parsed = crudMethod(method("update_by_email", "string", "contact"), contact());
    assert.equal(parsed.verb, "update");
    assert.deepEqual(parsed.predicate, [{ field: "email", type: "string", op: "eq" }]);
    assert.ok(!setFieldsOf(parsed, contact()).some((field) => field.name === "email"));
  });

  it("maps update_set_username_last_name_by_email", () => {
    const parsed = crudMethod(
      method("update_set_username_last_name_by_email", "string", "contact"),
      contact(),
    );
    assert.deepEqual(parsed.setFields, ["username", "last_name"]);
    assert.deepEqual(
      paramsOf(parsed, contact()).map((param) => param.field),
      ["username", "last_name", "email"],
    );
  });

  it("maps delete_by_email and delete_by_greater_than_age", () => {
    const byEmail = crudMethod(method("delete_by_email", "string", "contact"), contact());
    assert.equal(byEmail.verb, "delete");
    assert.deepEqual(byEmail.predicate, [{ field: "email", type: "string", op: "eq" }]);
    const byAge = crudMethod(method("delete_by_greater_than_age", "integer", "contact"), contact());
    assert.deepEqual(byAge.predicate, [{ field: "age", type: "integer", op: "gt" }]);
  });

  it("keeps item-keyed update_by and delete_by", () => {
    const update = crudMethod(method("update_by", "contact", "contact"), contact());
    const remove = crudMethod(method("delete_by", "contact", "contact"), contact());
    assert.equal(update.itemKeyed, true);
    assert.equal(remove.itemKeyed, true);
  });
});

describe("crudMethod aggregates", () => {
  it("maps get_max_by_age_by_name", () => {
    const parsed = crudMethod(method("get_max_by_age_by_name", "string", "contact[]"), contact());
    assert.deepEqual(parsed.aggregate, { fn: "max", field: "age" });
    assert.deepEqual(parsed.groupBy, ["name"]);
    assert.deepEqual(selectFieldsOf(parsed, contact()), [
      { kind: "column", field: "name" },
      { kind: "aggregate", fn: "max", field: "age" },
    ]);
  });

  it("maps get_max_by_age_by_greater_than_age", () => {
    const parsed = crudMethod(
      method("get_max_by_age_by_greater_than_age", "integer", "integer"),
      contact(),
    );
    assert.deepEqual(parsed.aggregate, { fn: "max", field: "age" });
    assert.deepEqual(parsed.groupBy, []);
    assert.deepEqual(parsed.predicate, [{ field: "age", type: "integer", op: "gt" }]);
  });

  it("maps get_sum_by_age_by_greater_than_age", () => {
    const parsed = crudMethod(
      method("get_sum_by_age_by_greater_than_age", "integer", "integer"),
      contact(),
    );
    assert.deepEqual(parsed.aggregate, { fn: "sum", field: "age" });
    assert.deepEqual(parsed.predicate, [{ field: "age", type: "integer", op: "gt" }]);
  });

  it("maps get_count_by_greater_than_age", () => {
    const parsed = crudMethod(
      method("get_count_by_greater_than_age", "integer", "integer"),
      contact(),
    );
    assert.deepEqual(parsed.aggregate, { fn: "count" });
    assert.deepEqual(selectFieldsOf(parsed, contact()), [
      { kind: "aggregate", fn: "count", field: "*" },
    ]);
  });
});

describe("crudConvention", () => {
  it("maps get_by_email, update_by, and delete_by", () => {
    assert.deepEqual(crudConvention(method("get_by_email", "string", "contact[]"), contact()), {
      kind: "get_by",
      field: "email",
    });
    assert.deepEqual(crudConvention(method("update_by", "contact", "contact"), contact()), { kind: "update_by" });
    assert.deepEqual(crudConvention(method("delete_by", "contact", "contact"), contact()), { kind: "delete_by" });
  });

  it("maps create with create_model", () => {
    const parsed = crudMethod({ name: "create", input: "contact_create", output: "contact", createModel: "contact_create" }, contact());
    assert.equal(parsed.verb, "create");
    assert.equal(parsed.createInput, "contact_create");
    assert.deepEqual(paramsOf(parsed, contact()), [{ field: "input", type: "contact_create" }]);
    assert.deepEqual(
      paramsOf({ ...parsed, createInput: undefined }, contact()),
      [{ field: "input", type: "contact" }],
    );
  });

  it("rejects create_model on other methods and create without create_model", () => {
    assert.throws(
      () => crudMethod({ name: "get_by_email", input: "string", output: "contact[]", createModel: "contact_create" }, contact()),
      /create_model is only for create/,
    );
    assert.throws(() => crudMethod(method("create", "contact_create", "contact"), contact()), /option create_model required/);
    assert.throws(
      () => crudMethod({ name: "create", input: "contact", output: "contact", createModel: "contact_create" }, contact()),
      /expected input contact_create/,
    );
  });

  it("rejects names that are not a convention", () => {
    assert.throws(() => crudMethod(method("patch_by_email", "string", "contact"), contact()), /unknown method convention/);
    assert.throws(
      () => crudConvention(method("get_by_email_order_by_name_desc", "string", "contact[]"), contact()),
      /unknown method convention/,
    );
  });

  it("rejects mismatched input, output, order, set fields, and aggregates", () => {
    assert.throws(() => crudMethod(method("update_by", "string", "contact"), contact()), /expected input contact/);
    assert.throws(() => crudMethod(method("get_by_email", "integer", "contact[]"), contact()), /expected input string/);
    assert.throws(() => crudMethod(method("get_by_email", "string", "contact"), contact()), /expected output contact\[\]/);
    assert.throws(
      () => crudMethod(method("get_by_email_order_by_name_sideways", "string", "contact[]"), contact()),
      /unknown order direction/,
    );
    assert.throws(
      () => crudMethod(method("update_set_missing_by_email", "string", "contact"), contact()),
      /unknown set field/,
    );
    assert.throws(() => crudMethod(method("get_max", "string", "integer"), contact()), /needs a measure field/);
    assert.throws(
      () => crudMethod(method("delete_by_email_order_by_name_desc", "string", "contact"), contact()),
      /delete cannot order/,
    );
    assert.throws(() => crudMethod(method("update_email", "string", "contact"), contact()), /unknown method convention/);
    assert.throws(() => crudMethod(method("delete_email", "string", "contact"), contact()), /unknown method convention/);
    assert.throws(() => crudMethod(method("get_email", "string", "contact[]"), contact()), /unknown method convention/);
  });

  it("maps remaining comparison ops and skips collection fields", () => {
    const bound: Type = {
      name: "note",
      tags: ["view_type"],
      kind: "object",
      fields: [
        field("title"),
        field("age", { type: "integer" }),
        {
          name: "labels",
          type: "label",
          kind: "type",
          base: "label",
          isArray: true,
          isNullable: false,
        },
        {
          name: "attrs",
          type: "string",
          kind: "type",
          base: "string",
          isArray: false,
          isMap: true,
          isNullable: false,
        },
      ],
    };
    assert.deepEqual(
      crudMethod(method("get_by_not_equal_age", "integer", "note[]"), bound).predicate,
      [{ field: "age", type: "integer", op: "ne" }],
    );
    assert.deepEqual(
      crudMethod(method("get_by_less_than_age", "integer", "note[]"), bound).predicate,
      [{ field: "age", type: "integer", op: "lt" }],
    );
    assert.deepEqual(
      crudMethod(method("get_by_greater_than_or_equal_age", "integer", "note[]"), bound).predicate,
      [{ field: "age", type: "integer", op: "ge" }],
    );
    assert.deepEqual(
      crudMethod(method("get_by_less_than_or_equal_age", "integer", "note[]"), bound).predicate,
      [{ field: "age", type: "integer", op: "le" }],
    );
    assert.deepEqual(
      selectFieldsOf(crudMethod(method("get_by_title", "string", "note[]"), bound), bound).map((field) => field.field),
      ["title", "age"],
    );
  });
});
