import { describe, expect, it } from "vitest";
import {
  CRUDRepository,
  Datasource,
  DictionaryMapper,
  EnrichmentPropertyType,
  FlatToNestedEnrichmentStrategy,
  Native,
  Schema,
  WhereText,
  type Cells,
  type SchemaColumn,
} from "@deterministic-code/datasources";
import { collectAsync } from "../../../datasources/src/collectAsync.ts";
import { SqliteDriver } from "../src/SqliteDriver.ts";

class ContactRow {}
class AddressRow {}
class PhoneRow {}
class SettingRow {}

const named = (columns: [string, boolean][]) =>
  new Schema(
    Object.fromEntries(
      columns.map(([name, isId]): [string, SchemaColumn] => [
        name,
        { type: "string", nullable: false, hasDefault: false, isId },
      ]),
    ),
  );

const empty = new Schema({});

const seed = async () => {
  const ds = new Datasource("sqlite", new SqliteDriver(), { DATASOURCE_URL: "sqlite:///:memory:" });
  const connection = await ds.createConnection();
  await connection.open();
  const command = connection.createCommand();
  await command.executeNative(new Native("CREATE TABLE contacts (id INTEGER PRIMARY KEY, first_name TEXT)"));
  await command.executeNative(new Native("CREATE TABLE addresses (id INTEGER PRIMARY KEY, contact_id INTEGER, city TEXT)"));
  await command.executeNative(new Native("CREATE TABLE phones (id INTEGER PRIMARY KEY, contact_id INTEGER, number TEXT)"));
  await command.executeNative(
    new Native("CREATE TABLE contact_settings (contact_id INTEGER, key TEXT, value TEXT, PRIMARY KEY (contact_id, key))"),
  );
  await command.executeNative(new Native("INSERT INTO contacts (id, first_name) VALUES (1, 'First1'), (2, 'First2')"));
  await command.executeNative(
    new Native(
      "INSERT INTO addresses (id, contact_id, city) VALUES (1, 1, 'Town'), (2, 1, 'Other'), (3, 2, 'West'), (4, 2, 'East')",
    ),
  );
  await command.executeNative(
    new Native(
      "INSERT INTO phones (id, contact_id, number) VALUES (1, 1, '5550000'), (2, 1, '5550001'), (3, 2, '5550002'), (4, 2, '5550003')",
    ),
  );
  await command.executeNative(
    new Native(
      "INSERT INTO contact_settings (contact_id, key, value) VALUES (1, 'k0', 'light'), (1, 'k1', 'dark'), (2, 'k0', 'on'), (2, 'k1', 'off')",
    ),
  );
  return connection;
};

const rowRepo = <T>(
  type: new () => T,
  connection: Awaited<ReturnType<typeof seed>>,
  entity: string,
  table: string,
  columns: string[],
  ids: string[],
  schema: Schema,
) =>
  new CRUDRepository<T>(connection, {
    type,
    entity,
    ids,
    entityMapper: new DictionaryMapper([
      [entity, table],
      [type.name, table],
    ]),
    propertyMappings: new DictionaryMapper([
      ["contactId", "contact_id"],
      ["firstName", "first_name"],
    ]),
    readProperties: columns,
    schema,
  });

const joinRepo = (connection: Awaited<ReturnType<typeof seed>>, schema: Schema) =>
  new CRUDRepository<ContactRow>(connection, {
    type: ContactRow,
    entity: "Contact",
    ids: ["id"],
    entityMapper: new DictionaryMapper([
      ["Contact", "contacts"],
      ["ContactRow", "contacts"],
      ["Address", "addresses"],
      ["AddressRow", "addresses"],
      ["Phone", "phones"],
      ["PhoneRow", "phones"],
      ["ContactSettings", "contact_settings"],
      ["SettingRow", "contact_settings"],
    ]),
    propertyMappings: new DictionaryMapper([
      ["contactId", "contact_id"],
      ["firstName", "first_name"],
    ]),
    readProperties: ["id", "firstName"],
    schema,
  });

const listed = (row: Cells, name: string): Cells[] => {
  const value = row[name];
  return Array.isArray(value) ? (value as Cells[]) : [];
};

describe("flat to nested row schema sqlite", () => {
  it("row schema fills lists and dictionary", async () => {
    const connection = await seed();
    const contactSchema = named([
      ["id", true],
      ["firstName", false],
    ]);
    const contacts = rowRepo(ContactRow, connection, "Contact", "contacts", ["id", "firstName"], ["id"], contactSchema);
    const join = joinRepo(connection, contactSchema);
    contacts.addEnriched(
      { destinationProperty: "addresses", sourceProperty: "id", relatedKey: "contactId", type: EnrichmentPropertyType.List },
      rowRepo(
        AddressRow,
        connection,
        "Address",
        "addresses",
        ["id", "contactId", "city"],
        ["id"],
        named([
          ["id", true],
          ["contactId", false],
          ["city", false],
        ]),
      ),
      new FlatToNestedEnrichmentStrategy(join),
    );
    contacts.addEnriched(
      { destinationProperty: "phones", sourceProperty: "id", relatedKey: "contactId", type: EnrichmentPropertyType.List },
      rowRepo(
        PhoneRow,
        connection,
        "Phone",
        "phones",
        ["id", "contactId", "number"],
        ["id"],
        named([
          ["id", true],
          ["contactId", false],
          ["number", false],
        ]),
      ),
      new FlatToNestedEnrichmentStrategy(join),
    );
    contacts.addEnriched(
      {
        destinationProperty: "settings",
        sourceProperty: "id",
        relatedKey: "contactId",
        relatedProperty: "value",
        type: EnrichmentPropertyType.Dictionary,
        dictionaryKey: "key",
      },
      rowRepo(
        SettingRow,
        connection,
        "ContactSettings",
        "contact_settings",
        ["contactId", "key", "value"],
        ["contactId", "key"],
        named([
          ["contactId", false],
          ["key", true],
          ["value", false],
        ]),
      ),
      new FlatToNestedEnrichmentStrategy(join),
    );
    const loaded = await collectAsync(contacts.read(new WhereText("id IN (1, 2)")));
    expect(loaded).toHaveLength(2);
    for (const row of loaded) {
      expect(listed(row as Cells, "addresses")).toHaveLength(2);
      expect(listed(row as Cells, "phones")).toHaveLength(2);
      expect(Object.keys((row as Cells).settings as object)).toHaveLength(2);
    }
    const cities = listed(loaded[0] as Cells, "addresses").map((address) => address.city);
    expect(cities).toEqual(expect.arrayContaining(["Town", "Other"]));
  });

  it("empty row schema does not select city", async () => {
    const connection = await seed();
    const contacts = rowRepo(ContactRow, connection, "Contact", "contacts", ["id", "firstName"], ["id"], empty);
    const join = joinRepo(connection, empty);
    contacts.addEnriched(
      { destinationProperty: "addresses", sourceProperty: "id", relatedKey: "contactId", type: EnrichmentPropertyType.List },
      rowRepo(AddressRow, connection, "Address", "addresses", ["id", "contactId", "city"], ["id"], empty),
      new FlatToNestedEnrichmentStrategy(join),
    );
    const loaded = await collectAsync(contacts.read(new WhereText("id IN (1, 2)")));
    expect(loaded).toHaveLength(2);
    for (const row of loaded) {
      expect(listed(row as Cells, "addresses")).toEqual([]);
    }
  });
});
