import { beforeEach, describe, expect, it } from "vitest";
import {
  ChangeCasingMapper,
  ConsoleCommandMiddleware,
  CRUDRepository,
  createCRUDRepositoryOptions,
  Datasource,
  DatasourceFactory,
  DictionaryMapper,
  ForeignKey,
  FlatToNestedMapper,
  InsertStatement,
  CreateIndexStatement,
  CreateTableStatement,
  CreateTriggerStatement,
  RebuildColumn,
  RebuildTableStatement,
  Native,
  NotNull,
  PrimaryKey,
  ReturnStatement,
  MetaDataRowTypeConverter,
  SchemaOf,
  StatementTextRenderer,
  TransformMapper,
} from "@deterministic-code/datasources";
import {
  loadDialect,
  runSpec,
  specFiles,
} from "../../../sql-spec-runner.ts";
import { SqliteCommand } from "../src/command.ts";
import { SqliteConnection } from "../src/connection.ts";
import { SqliteDriver } from "../src/SqliteDriver.ts";
import { SqliteStatementRenderer } from "../src/SqliteStatementRenderer.ts";
import { applySchema } from "../../../schema-spec.ts";

const dialect = loadDialect(
  "sqlite",
  (statement) => new StatementTextRenderer(t => new SqliteStatementRenderer(t)).render(statement),
);

class NameValue {
  name = "";
  value = "";
}

class Item {
  id = 0;
  name = "";
}

class FlagsRow {
  enabled = false;
  count = 0;
}

class Stamp {
  created = new Date(0);
}

class Contact {
  name = "";
}

class User {
  id = 0;
  username = "";
  email = "";
  contact_name1 = "";
  contact_name2 = "";
  contacts: Contact[] = [];
}

describe("shared sql specs", () => {
  for (const file of specFiles()) {
    it(file.split("/").pop()!, async () => {
      await runSpec(file, dialect, {
        openSession: async (filename) => {
          const connection = SqliteConnection.from({
            DATASOURCE_URL: filename === ":memory:" ? "sqlite:///:memory:" : `sqlite:///${filename}`,
          });
          return { connection, command: new SqliteCommand(connection) };
        },
        closedCommand: () =>
          new SqliteCommand(new SqliteConnection()),
      });
    });
  }
});

describe("command", () => {
  beforeEach(() => {
    DatasourceFactory.reset();
    DatasourceFactory.register("sqlite", new SqliteDriver());
    delete process.env.INSTALLED_PROVIDERS;
    delete process.env.DATASOURCE_URL;
    process.env.PROVIDER = "sqlite";
  });

  it("reads a boolean column as bool and leaves an integer", async () => {
    const ds = Datasource.default;
    await using connection = await ds.createConnection();
    await connection.open();
    const command = connection.createCommand();
    await applySchema(connection, "flags");
    command.schema = SchemaOf.from(FlagsRow);
    await command.executeNative(new Native("INSERT INTO flags (enabled, count) VALUES (1, 1)"));
    await using reader = await command.executeReaderNative(new Native("SELECT enabled, count, 1 AS one FROM flags"));
    expect(await reader.next()).toBe(true);
    expect(reader.current).toEqual({ enabled: true, count: 1, one: 1 });
  });

  it("reads a boolean column as int when schema is missing", async () => {
    const ds = Datasource.default;
    await using connection = await ds.createConnection();
    await connection.open();
    const command = connection.createCommand();
    await applySchema(connection, "flags");
    await command.executeNative(new Native("INSERT INTO flags (enabled, count) VALUES (1, 1)"));
    await using reader = await command.executeReaderNative(new Native("SELECT enabled, count FROM flags"));
    expect(await reader.next()).toBe(true);
    expect(reader.current).toEqual({ enabled: 1, count: 1 });
  });

  it("reads datetime text when schema is set", async () => {
    const ds = Datasource.default;
    await using connection = await ds.createConnection();
    await connection.open();
    const command = connection.createCommand();
    await applySchema(connection, "pipeline-users");
    command.schema = SchemaOf.from(Stamp);
    await command.executeNative(
      new Native(
        "INSERT INTO users (id, uuid, name, is_enabled, created) VALUES (1, '11111111-1111-1111-1111-111111111111', 'ada', 1, '2001-01-01T00:00:00.000Z')",
      ),
    );
    await using reader = await command.executeReaderNative(new Native("SELECT created FROM users"));
    expect(await reader.next()).toBe(true);
    expect(reader.current?.created).toEqual(new Date("2001-01-01T00:00:00.000Z"));
  });

  it("run executeReader on a simple list", async () => {
    const ds = Datasource.default;
    const command = await ds.createCommand();
    await applySchema(command.connection, "items");
    await command.executeNative(new Native("INSERT INTO items (id, name) VALUES (1, 'ada')"));
    await command.executeNative(new Native("INSERT INTO items (id, name) VALUES (2, 'grace')"));
    await command.executeNative(new Native("INSERT INTO items (id, name) VALUES (3, 'bea')"));
    await using reader = await command.executeReader("SELECT id, name FROM items");
    const rows = await Array.fromAsync(reader.read());
    expect(rows).toEqual([
      { id: 1, name: "ada" },
      { id: 2, name: "grace" },
      { id: 3, name: "bea" },
    ]);
  });

  it("read and apply case mappings", async () => {
    const ds = Datasource.default;
    const command = await ds.createCommand();
    await applySchema(command.connection, "case-contacts");
    await command.executeNative(new Native("INSERT INTO contacts (user_id, first_name) VALUES (1, 'Ada')"));
    await using reader = await command.executeReader("SELECT user_id, first_name FROM contacts");
    const casing = new ChangeCasingMapper("pascalCase", "snakeCase");
    const mapped = await Array.fromAsync(reader.read(), (source) =>
      Object.fromEntries(Object.entries(source).map(([key, value]) => [casing.reverseMap(key), value])),
    );
    expect(mapped).toEqual([{ UserId: 1, FirstName: "Ada" }]);
  });

  it("executeReader, then apply flat to nested mapper", async () => {
    const ds = Datasource.default;
    const command = await ds.createCommand();
    await applySchema(command.connection, "flat-users");
    await command.executeNative(new Native("INSERT INTO users (id, username, contact_name) VALUES (1, 'bobby', 'bob')"));
    await command.executeNative(new Native("INSERT INTO users (id, username, contact_name) VALUES (1, 'bobby', 'roberta')"));
    await using reader = await command.executeReader("SELECT id, username, contact_name FROM users");
    const rows = await Array.fromAsync(reader.read());
    const mapper = new FlatToNestedMapper<{
      id: number;
      username: string;
      contacts: { name: string }[];
    }>({
      key: "id",
      fields: {
        id: "id",
        username: "username",
        contacts: { key: "contact_name", fields: { name: "contact_name" } },
      },
    });
    const nested = mapper.map(rows);
    expect(nested).toEqual([
      { id: 1, username: "bobby", contacts: [{ name: "bob" }, { name: "roberta" }] },
    ]);
  });

  it("run executeReader and return NameValues", async () => {
    const ds = Datasource.default;
    await using connection = await ds.createConnection();
    await connection.open();
    const command = connection.createCommand();
    await applySchema(connection, "settings");
    await command.executeNative(new Native("INSERT INTO settings (name, value) VALUES ('theme', 'dark')"));
    await command.executeNative(new Native("INSERT INTO settings (name, value) VALUES ('lang', 'en')"));
    await command.executeNative(new Native("INSERT INTO settings (name, value) VALUES ('size', 'lg')"));
    await using reader = await command.executeReader("SELECT name, value FROM settings");
    const converter = new MetaDataRowTypeConverter<NameValue>();
    const items = await Array.fromAsync(reader.read(), (row) => converter.convert(row, NameValue));
    expect(items).toEqual([
      { name: "theme", value: "dark" },
      { name: "lang", value: "en" },
      { name: "size", value: "lg" },
    ]);
  });

  it("execute, insert, read, update, and delete", async () => {
    const ds = Datasource.default;
    await using connection = await ds.createConnection();
    await connection.open();
    const command = connection.createCommand();
    await applySchema(connection, "items");
    await command.execute("INSERT INTO items (id, name) VALUES ($id, $name)", [
      { name: "id", value: 1 },
      { name: "name", value: "a" },
    ]);
    const converter = new MetaDataRowTypeConverter<Item>();
    await using createdReader = await command.executeReader("SELECT id, name FROM items WHERE id = $id", [
      { name: "id", value: 1 },
    ]);
    const created = await Array.fromAsync(createdReader.read(), (row) => converter.convert(row, Item));
    const response = await command.execute("UPDATE items SET name = $name WHERE id = $id", [
      { name: "id", value: 1 },
      { name: "name", value: "A" },
    ]);
    await using updatedReader = await command.executeReader("SELECT id, name FROM items WHERE id = $id", [
      { name: "id", value: 1 },
    ]);
    const updated = await Array.fromAsync(updatedReader.read(), (row) => converter.convert(row, Item));
    await command.execute("DELETE FROM items WHERE id = $id", [{ name: "id", value: 1 }]);
    await using goneReader = await command.executeReader("SELECT id, name FROM items WHERE id = $id", [
      { name: "id", value: 1 },
    ]);
    const gone = await Array.fromAsync(goneReader.read(), (row) => converter.convert(row, Item));
    expect(created).toEqual([{ id: 1, name: "a" }]);
    expect(response.rowsAffected).toBe(1);
    expect(updated).toEqual([{ id: 1, name: "A" }]);
    expect(gone).toEqual([]);
  });

  it("maps flat contacts", async () => {
    const ds = Datasource.default;
    const command = await ds.createCommand();
    await applySchema(command.connection, "flat-contact-users");
    await command.executeNative(
      new Native(
        "INSERT INTO users (id, username, email, contact_name1, contact_name2) VALUES (1, 'bobby', 'bob@asdf.com', 'bob', 'roberta')",
      ),
    );
    await using reader = await command.executeReader(
      "SELECT contact_name1, contact_name2, email, id, username FROM users",
    );
    const converter = new MetaDataRowTypeConverter<User>();
    const userContactsMapper = () =>
      new TransformMapper<User, User>(
        (row) => {
          row.contacts = [
            Object.assign(new Contact(), { name: row.contact_name1 }),
            Object.assign(new Contact(), { name: row.contact_name2 }),
          ];
          return row;
        },
        (user) => {
          user.contact_name1 = user.contacts[0]?.name ?? "";
          user.contact_name2 = user.contacts[1]?.name ?? "";
          return user;
        },
      );
    const mapper = userContactsMapper();
    const users = await Array.fromAsync(reader.read(), (row) => mapper.map(converter.convert(row, User)));
    expect(users[0]?.username).toBe("bobby");
    expect(users[0]?.email).toBe("bob@asdf.com");
    expect(users[0]?.contacts.map((contact) => contact.name)).toEqual(["bob", "roberta"]);
  });

  it("reads multiple results returned in a single command", async () => {
    const ds = Datasource.default;
    const command = await ds.createCommand();
    await using reader = await command.executeReaderNative(new Native("SELECT 1 AS id\nGO\nSELECT 2 AS id"));
    const first: { id: number }[] = [];
    while (await reader.next()) first.push(reader.current as { id: number });
    const moved = await reader.nextResult();
    const second: { id: number }[] = [];
    while (await reader.next()) second.push(reader.current as { id: number });
    const again = await reader.nextResult();
    expect(moved).toBe(true);
    expect(again).toBe(false);
    expect(first[0]?.id).toBe(1);
    expect(second[0]?.id).toBe(2);
  });

  it("logs AfterCommand rows for a select", async () => {
    const ds = Datasource.default;
    const command = await ds.createCommand();
    const lines: string[] = [];
    command.addMiddleware(
      new ConsoleCommandMiddleware((line) => lines.push(line), () => new Date("2026-09-22T00:00:00.000Z"), {
        isVerbose: "true",
      }),
    );
    await using reader = await command.executeReaderNative(new Native("SELECT 1 AS id"));
    expect(await reader.next()).toBe(true);
    expect(lines.some((line) => line.includes("[AfterCommand]-[{id: 1}]"))).toBe(true);
  });

  it("rebuilds a table and keeps indexes and triggers", async () => {
    const connection = SqliteConnection.from({ DATASOURCE_URL: "sqlite:///:memory:" });
    await connection.open();
    const command = new SqliteCommand(connection);
    await command.executeNative(
      new Native(
        "PRAGMA foreign_keys = ON\nGO\nCREATE TABLE items (id INTEGER PRIMARY KEY, n TEXT)\nGO\nCREATE INDEX ix_items_n ON items(n)\nGO\nCREATE TRIGGER trg_items AFTER UPDATE ON items BEGIN SELECT 1; END\nGO\nINSERT INTO items (id, n) VALUES (1, '2')",
      ),
    );
    await command.executeStatement(
      new RebuildTableStatement(
        "items",
        new CreateTableStatement("items", [
          { name: "id", type: "INTEGER" },
          { name: "n", type: "INTEGER" },
        ]),
        [new RebuildColumn("id", "id"), new RebuildColumn("n", "n", "INTEGER")],
        [
          new CreateIndexStatement("ix_items_n", "items", ["n"]),
          new CreateTriggerStatement("items", "trg_items", "n", "id"),
        ],
      ),
    );
    await using values = await command.executeReaderNative(new Native("SELECT n FROM items"));
    expect(await values.next()).toBe(true);
    expect(values.current?.n).toBe(2);
    await using indexes = await command.executeReaderNative(
      new Native("SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = 'items'"),
    );
    expect(await indexes.next()).toBe(true);
    await using triggers = await command.executeReaderNative(
      new Native("SELECT name FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'items'"),
    );
    expect(await triggers.next()).toBe(true);
  });

  it("rolls back a rebuild when foreign keys fail", async () => {
    const connection = SqliteConnection.from({ DATASOURCE_URL: "sqlite:///:memory:" });
    await connection.open();
    const command = new SqliteCommand(connection);
    await command.executeNative(
      new Native(
        "CREATE TABLE parents (id INTEGER PRIMARY KEY)\nGO\nCREATE TABLE children (id INTEGER PRIMARY KEY, parent_id INTEGER)\nGO\nINSERT INTO children (id, parent_id) VALUES (1, 99)",
      ),
    );
    await expect(
      command.executeStatement(
        new RebuildTableStatement(
          "children",
          new CreateTableStatement(
            "children",
            [
              { name: "id", type: "INTEGER" },
              { name: "parent_id", type: "INTEGER" },
            ],
            [new ForeignKey("fk_children_parent", ["parent_id"], "parents", ["id"])],
          ),
          [new RebuildColumn("id", "id"), new RebuildColumn("parent_id", "parent_id")],
        ),
      ),
    ).rejects.toThrow("RebuildTableStatement failed integrity checks");
    await using reader = await command.executeReaderNative(new Native("SELECT parent_id FROM children"));
    expect(await reader.next()).toBe(true);
    expect(reader.current?.parent_id).toBe(99);
    await using leftover = await command.executeReaderNative(
      new Native("SELECT name FROM sqlite_master WHERE name LIKE 'children%'"),
    );
    const names: string[] = [];
    while (await leftover.next()) names.push(String(leftover.current?.name ?? ""));
    expect(names).toContain("children");
    expect(names).not.toContain("children__new");
  });

  it("rebuilds a referenced table with rows when foreign keys stay on", async () => {
    const connection = SqliteConnection.from({ DATASOURCE_URL: "sqlite:///:memory:" });
    await connection.open();
    const command = new SqliteCommand(connection);
    await command.executeNative(
      new Native(
        'PRAGMA foreign_keys = ON\nGO\nCREATE TABLE "parents" ("id" INTEGER PRIMARY KEY NOT NULL, "name" VARCHAR(128) NOT NULL)\nGO\nCREATE TABLE "children" ("id" INTEGER PRIMARY KEY NOT NULL, "parent_id" INTEGER NOT NULL, CONSTRAINT "children_parent_id_foreign_key" FOREIGN KEY ("parent_id") REFERENCES "parents" ("id"))\nGO\nINSERT INTO "parents" ("id", "name") VALUES (1, \'a\')\nGO\nINSERT INTO "children" ("id", "parent_id") VALUES (1, 1)',
      ),
    );
    const rebuild = new RebuildTableStatement(
      "parents",
      new CreateTableStatement(
        "parents",
        [
          { name: "id", type: "INTEGER", notNull: new NotNull() },
          { name: "name", type: "VARCHAR(512)", notNull: new NotNull() },
        ],
        [new PrimaryKey("pk_parents", ["id"])],
      ),
      [new RebuildColumn("id", "id"), new RebuildColumn("name", "name", "VARCHAR(512)")],
    );
    const sql = new StatementTextRenderer(t => new SqliteStatementRenderer(t)).render(rebuild);
    await command.executeNative(new Native(`BEGIN\nGO\n${sql}\nGO\nCOMMIT`));
    await using schema = await command.executeReaderNative(
      new Native("SELECT sql FROM sqlite_master WHERE name = 'parents'"),
    );
    expect(await schema.next()).toBe(true);
    expect(String(schema.current?.sql ?? "")).toContain("VARCHAR(512)");
    await using children = await command.executeReaderNative(new Native("SELECT parent_id FROM children"));
    expect(await children.next()).toBe(true);
    expect(children.current?.parent_id).toBe(1);
    await command.executeNative(new Native("INSERT INTO parents (id, name) VALUES (2, 'b')"));
    await using leftover = await command.executeReaderNative(
      new Native("SELECT name FROM sqlite_master WHERE name LIKE 'parents%'"),
    );
    const names: string[] = [];
    while (await leftover.next()) names.push(String(leftover.current?.name ?? ""));
    expect(names).toContain("parents");
    expect(names).not.toContain("parents__new");
  });
});

describe("return statement", () => {
  it("create puts the inserted id on the item", async () => {
    const connection = SqliteConnection.from({ DATASOURCE_URL: "sqlite:///:memory:" });
    await connection.open();
    const command = new SqliteCommand(connection);
    await command.executeNative(new Native("CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT)"));
    const native = await command.executeNative(new Native("INSERT INTO items (name) VALUES ('ada')"));
    expect(native.result).toBeNull();
    const fields = [{ name: "name", value: "bea" }];
    const inserted = await command.executeStatement(new InsertStatement("items", fields, "id"), fields);
    expect(inserted.result).not.toBeNull();
    expect(inserted.result).toBe(2);
    const repo = new CRUDRepository(connection, {
      ...createCRUDRepositoryOptions(Item),
      ids: ["id"],
      entity: "items",
    });
    const created = await repo.create(Object.assign(new Item(), { name: "cee" }));
    expect(created.id).toBeGreaterThan(0);
    const next = await repo.create(Object.assign(new Item(), { name: "dee" }));
    expect(next.id).toBeGreaterThan(created.id);
  });

  it("create then child insert uses the parent id", async () => {
    class ParentContact {
      id!: number;
      name = "";
    }
    class Address {
      id!: number;
      contactId!: number;
      line1 = "";
    }
    const connection = SqliteConnection.from({ DATASOURCE_URL: "sqlite:///:memory:" });
    await connection.open();
    const command = new SqliteCommand(connection);
    await command.executeNative(
      new Native(
        "CREATE TABLE contacts (id INTEGER PRIMARY KEY, name TEXT NOT NULL)\nGO\nCREATE TABLE addresses (id INTEGER PRIMARY KEY, contact_id INTEGER NOT NULL, line1 TEXT NOT NULL)",
      ),
    );
    const contacts = new CRUDRepository(connection, {
      ...createCRUDRepositoryOptions(ParentContact),
      ids: ["id"],
      entity: "contacts",
      createProperties: ["name"],
    });
    const addresses = new CRUDRepository(connection, {
      ...createCRUDRepositoryOptions(Address),
      ids: ["id"],
      entity: "addresses",
      createProperties: ["contactId", "line1"],
      propertyMappings: new DictionaryMapper([["contactId", "contact_id"]]),
    });
    const created = await contacts.create(Object.assign(new ParentContact(), { name: "ada" }));
    await addresses.create(Object.assign(new Address(), { contactId: created.id, line1: "12 Engine" }));
    await using reader = await command.executeReaderNative(
      new Native("SELECT contact_id FROM addresses"),
    );
    expect(await reader.next()).toBe(true);
    expect(reader.current?.contact_id).toBe(created.id);
  });

  it("selects a scalar", async () => {
    const connection = SqliteConnection.from({ DATASOURCE_URL: "sqlite:///:memory:" });
    await connection.open();
    const command = new SqliteCommand(connection);
    const parameters = [{ name: "x", value: -3 }];
    const response = await command.executeStatement(
      new ReturnStatement("abs", parameters),
      parameters,
    );
    expect(response.result).toBe(3);
  });
});
