import { describe, expect, it } from "vitest";
import { selectFieldAliases } from "./SelectFieldAliases.ts";

describe("selectFieldAliases", () => {
  it("caches equal aliases", () => {
    const fields = ["Contact.Id", "Address.Id"];
    const first = selectFieldAliases("Contact", fields);
    const second = selectFieldAliases("Contact", fields);
    expect(first).toBe(second);
    expect(first).toEqual(["Id", "AddressId"]);
    expect(selectFieldAliases("Contact", ["Contact.Id"], [undefined])).toEqual(["Id"]);
    for (let i = 0; i < 257; i++) selectFieldAliases(`T${i}`, ["T.Id"]);
    expect(selectFieldAliases("Contact", fields)).toEqual(["Id", "AddressId"]);
  });
});
