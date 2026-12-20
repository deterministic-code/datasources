import { describe, expect, it } from "vitest";
import { CRUDRepository } from "./CRUDRepository.ts";
import { EnrichmentPropertyType } from "./EnrichmentPropertyType.ts";
import { FlatToNestedEnrichmentStrategy } from "./FlatToNestedEnrichmentStrategy.ts";
import { SchemaOf } from "./SchemaOf.ts";
import { Schema, type SchemaColumn } from "./Schema.ts";
import type { Cells, Value } from "./converters/Value.ts";
import { TypeConverter } from "./converters/TypeConverter.ts";
import { CommandMiddlewareHost } from "./CommandMiddlewareHost.ts";
import { Native } from "./statements/Native.ts";
import type { ICommand } from "./ICommand.ts";
import type { Parameter } from "./Parameter.ts";
import type { IReader } from "./IReader.ts";
import { Response } from "./Response.ts";
import type { Row } from "./Row.ts";
import { MockConnection } from "./mocks/mock-connection.ts";
import { MockReader } from "./mocks/mock-reader.ts";

const listed = (row: Cells | undefined, name: string): Cells[] => {
  const value = row?.[name];
  return Array.isArray(value) ? (value as Cells[]) : [];
};

class ContactRow {}
class AddressRow {}
class SettingRow {}
class Street {
  id = 0;
  contact_id = 0;
  city = "";
}

class Host {
  id = 0;
  settings: Record<string, string> = {};
}

class Setting {
  contactId = 0;
  key = "";
  value = "";
}

class TimedContact {
  id = 0;
  created = new Date(0);
  addresses: TimedAddress[] = [];
}

class TimedAddress {
  id = 0;
  contactId = 0;
  created = new Date(0);
}

class TextToDate extends TypeConverter<Value, Value> {
  convert = (value: Value): Value => (typeof value === "string" ? new Date(value) : value);
  reverseConvert = (value: Value): Value => value;
}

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

const options = <T>(type: new () => T, entity: string, schema: Schema) => ({
  type,
  entity,
  schema,
  ids: ["id"],
});

describe("flat to nested row schema", () => {
  it("empty row schema cannot join without the source key", async () => {
    const connection = new MockConnection();
    const command = new QueueCommand(connection, [{ id: 1 }]);
    connection.command = command;
    const parents = new CRUDRepository<ContactRow>(connection, options(ContactRow, "Contact", empty));
    const children = new CRUDRepository<AddressRow>(connection, options(AddressRow, "Address", empty));
    parents.addEnriched(
      { destinationProperty: "addresses", sourceProperty: "id", relatedKey: "contactId", type: EnrichmentPropertyType.List },
      children,
      new FlatToNestedEnrichmentStrategy(parents),
    );
    const item = await parents.readSingle();
    expect(listed(item, "addresses")).toEqual([]);
    expect(command.texts.some((text) => text.includes("city"))).toBe(false);
  });

  it("row schema keeps each list child in the join", async () => {
    const connection = new MockConnection();
    const command = new QueueCommand(
      connection,
      [{ id: 1 }],
      [{ id: 1, AddressRowid: 10, contactId: 1, city: "Town" }],
    );
    connection.command = command;
    const parents = new CRUDRepository<ContactRow>(
      connection,
      options(ContactRow, "Contact", named([["id", true]])),
    );
    const children = new CRUDRepository<AddressRow>(
      connection,
      options(
        AddressRow,
        "Address",
        named([
          ["id", true],
          ["contactId", false],
          ["city", false],
        ]),
      ),
    );
    parents.addEnriched(
      { destinationProperty: "addresses", sourceProperty: "id", relatedKey: "contactId", type: EnrichmentPropertyType.List },
      children,
      new FlatToNestedEnrichmentStrategy(parents),
    );
    await parents.readSingle();
    expect(command.texts[1]).toContain("city");
    expect(command.texts[1]).toContain("AddressRow.id");
  });

  it("empty row schema cannot join a dictionary", async () => {
    const connection = new MockConnection();
    const command = new QueueCommand(connection, [{ id: 1 }]);
    connection.command = command;
    const parents = new CRUDRepository<ContactRow>(connection, options(ContactRow, "Contact", empty));
    const settings = new CRUDRepository<SettingRow>(connection, options(SettingRow, "ContactSettings", empty));
    parents.addEnriched(
      {
        destinationProperty: "settings",
        sourceProperty: "id",
        relatedKey: "contactId",
        relatedProperty: "value",
        type: EnrichmentPropertyType.Dictionary,
        dictionaryKey: "key",
      },
      settings,
      new FlatToNestedEnrichmentStrategy(parents),
    );
    const item = await parents.readSingle();
    expect(item?.settings).toBeUndefined();
    expect(command.texts[1]).toContain("key");
    expect(command.texts[1]).toContain("value");
  });

  it("typed dictionary join selects key and value", async () => {
    const connection = new MockConnection();
    const command = new QueueCommand(
      connection,
      [{ id: 1 }],
      [{ id: 1, contactId: 1, key: "theme", value: "dark" }],
    );
    connection.command = command;
    const parents = new CRUDRepository<Host>(connection, {
      type: Host,
      entity: "Host",
      schema: SchemaOf.from(Host),
    });
    const settings = new CRUDRepository<Setting>(connection, {
      type: Setting,
      entity: "Setting",
      schema: SchemaOf.from(Setting),
    });
    parents.addEnriched(
      {
        destinationProperty: "settings",
        sourceProperty: "id",
        relatedKey: "contactId",
        relatedProperty: "value",
        type: EnrichmentPropertyType.Dictionary,
        dictionaryKey: "key",
      },
      settings,
      new FlatToNestedEnrichmentStrategy(parents),
    );
    const item = await parents.readSingle();
    expect(item?.settings).toEqual({ theme: "dark" });
    expect(command.texts[1]).toContain("key");
    expect(command.texts[1]).toContain("value");
  });

  it("flat to nested converts join datetime strings", async () => {
    const stamp = "2020-01-02T03:04:05.000Z";
    const opened = new Date(stamp);
    const connection = new MockConnection();
    const command = new QueueCommand(
      connection,
      [{ id: 1, created: stamp }],
      [
        {
          id: 1,
          created: stamp,
          TimedAddressid: 10,
          contactId: 1,
          TimedAddresscreated: stamp,
        },
      ],
    );
    connection.command = command;
    const converters = { string: { Date: new TextToDate() } };
    const parents = new CRUDRepository<TimedContact>(connection, {
      type: TimedContact,
      entity: "TimedContact",
      schema: SchemaOf.from(TimedContact),
      rowTypeConverters: converters,
    });
    const addresses = new CRUDRepository<TimedAddress>(connection, {
      type: TimedAddress,
      entity: "TimedAddress",
      schema: SchemaOf.from(TimedAddress),
      rowTypeConverters: converters,
    });
    parents.addEnriched(
      { destinationProperty: "addresses", sourceProperty: "id", relatedKey: "contactId", type: EnrichmentPropertyType.List },
      addresses,
      new FlatToNestedEnrichmentStrategy(parents),
    );
    const item = await parents.readSingle();
    expect(item?.created).toEqual(opened);
    expect(item?.addresses).toHaveLength(1);
    expect(item?.addresses[0]?.created).toEqual(opened);
  });

  it("SchemaOf omits string fields and Object is empty", () => {
    const schema = SchemaOf.from(Street);
    expect(schema.columns.city).toBeUndefined();
    expect(schema.columns.id).toBeDefined();
    expect(SchemaOf.from(Object).columns).toEqual({});
  });
});

class QueueCommand extends CommandMiddlewareHost implements ICommand {
  texts: string[] = [];
  private readonly batches: Row[][];

  constructor(
    readonly connection: MockConnection,
    ...batches: Row[][]
  ) {
    super();
    this.batches = batches;
  }

  executeReaderNative = async (text: Native, _parameters?: Parameter[]): Promise<IReader<Cells>> => {
    this.texts.push(text.text);
    return new MockReader(this.batches.shift() ?? []);
  };

  executeNative = async (_text: Native, _parameters?: Parameter[]): Promise<Response> => new Response(null, 0);

  executeReader = (text: string, parameters?: Parameter[]): Promise<IReader<Cells>> =>
    this.executeReaderNative(new Native(text), parameters);

  execute = (text: string, parameters?: Parameter[]): Promise<Response> =>
    this.executeNative(new Native(text), parameters);
}
