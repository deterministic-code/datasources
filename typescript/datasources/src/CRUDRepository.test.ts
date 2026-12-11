import { describe, expect, it } from "vitest";
import { MemoryDriver } from "@deterministic-code/datasources-memory";
import { collectAsync } from "./collectAsync.ts";
import { CRUDRepository } from "./CRUDRepository.ts";
import { CascadeDeleteUpdateEnrichmentStrategy } from "./CascadeDeleteUpdateEnrichmentStrategy.ts";
import { DefaultCreateEnrichmentStrategy } from "./DefaultCreateEnrichmentStrategy.ts";
import { DefaultWriteEnrichmentStrategy } from "./DefaultWriteEnrichmentStrategy.ts";
import { ReadonlyRepository } from "./ReadonlyRepository.ts";
import type { IConnection } from "./IConnection.ts";
import type { ICRUDRepository } from "./ICRUDRepository.ts";
import type { IReadonlyRepository } from "./IReadonlyRepository.ts";
import type { IWriteEnrichmentStrategy } from "./IWriteEnrichmentStrategy.ts";
import type { Scalar } from "./builders/Scalar.ts";
import { DeleteEnrichmentStrategy } from "./DeleteEnrichmentStrategy.ts";
import { ChangeCasingMapper } from "./mappers/ChangeCasingMapper.ts";
import { DictionaryMapper } from "./mappers/DictionaryMapper.ts";
import type { IMapper } from "./mappers/IMapper.ts";
import { TransformMapper } from "./mappers/TransformMapper.ts";
import { Schema } from "./Schema.ts";
import type { ICommand } from "./ICommand.ts";
import type { ICommandMiddleware } from "./ICommandMiddleware.ts";
import { DefaultStatementTextRenderer } from "./statements/DefaultStatementTextRenderer.ts";
import { eq, Where } from "./statements/index.ts";
import type { IStatement } from "./statements/IStatement.ts";
import { Native } from "./statements/Native.ts";
import type { Parameter } from "./Parameter.ts";

class UserType {
  Id = 0;
  Name = "";
}

class Pref {
  Locale = "";
  Timezone = "";
}

class Setting {
  Id = 0;
  ParentId = 0;
  Name = "";
  Value = "";
}

class NotedSetting {
  Id = 0;
  ParentId = 0;
  Name = "";
  Note = "";
  Value = "";
}

class PrefRow {
  Id = 0;
  Uuid = "";
  ParentId = 0;
  Name = "";
  Locale = "";
  Timezone = "";
}

class Host {
  Id = 0;
  Label = "";
  Settings: Record<string, string> = {};
  Prefs: Record<string, Pref> = {};
}

class Parent {
  Id = 0;
  Type = new UserType();
  TypeName = "";
  Children: Child[] = [];
}

class Child {
  Id = 0;
  ParentId = 0;
  Type = new UserType();
  TypeName = "";
  Label = "";
  Notes: Note[] = [];
}

class Note {
  Id = 0;
  ChildId = 0;
  Text = "";
}

class Tagged {
  Id = 0;
  Label = "";
  Tags: Tag[] = [];
}

class Tag {
  Id = 0;
  Name = "";
}

class ParentTag {
  Id = 0;
  ParentId = 0;
  TagId = 0;
}

class Named {
  Id = 0;
  TypeName = "";
}

class Category {
  Id = 0;
  Name = "";
  Parent: Category | null = null;
}

class SkipDelete<T extends object> extends DeleteEnrichmentStrategy<T> {
  deleteChildren(): Promise<void> {
    return Promise.resolve();
  }

  deleteLinked(): Promise<void> {
    return Promise.resolve();
  }
}

type Seed = Record<string, Scalar>;

const snake = new ChangeCasingMapper("pascalCase", "snakeCase");
const references = new DictionaryMapper<string>([["Type", "type_id"]]);
const columns: IMapper<string, string> = new TransformMapper(
  (name) => {
    const mapped = references.map(name);
    return mapped !== name ? mapped : snake.map(name);
  },
  (name) => {
    const from = references.reverseMap(name);
    return from !== name ? from : snake.reverseMap(name);
  },
);

const repo = <T extends object>(
  type: new () => T,
  connection: IConnection,
  write?: IWriteEnrichmentStrategy<T>,
  schema?: Schema,
) =>
  new CRUDRepository<T>(connection, {
    type,
    propertyMappings: columns,
    write,
    ids: ["Id"],
    schema: schema ?? new Schema({
      Id: { type: "integer", nullable: false, hasDefault: false, isId: true },
    }),
  });

const settingSchema = new Schema({
  Id: { type: "integer", nullable: false, hasDefault: false, isId: true },
  ParentId: { type: "integer", nullable: false, hasDefault: false },
  Name: { type: "string", nullable: false, hasDefault: false },
  Value: { type: "string", nullable: false, hasDefault: false },
});

const prefSchema = new Schema({
  Id: { type: "integer", nullable: false, hasDefault: false, isId: true },
  Uuid: { type: "uuid", nullable: false, hasDefault: true },
  ParentId: { type: "integer", nullable: false, hasDefault: false },
  Name: { type: "string", nullable: false, hasDefault: false },
  Locale: { type: "string", nullable: false, hasDefault: false },
  Timezone: { type: "string", nullable: false, hasDefault: false },
});

const read = <T extends object>(type: new () => T, connection: IConnection) =>
  new ReadonlyRepository(connection, { type, propertyMappings: columns });

const setup = async (rows: Seed[] = []): Promise<IConnection> => {
  const connection = new MemoryDriver().connection();
  await connection.open();
  for (const row of rows) {
    const response = await connection.createCommand().execute(
      "insert",
      Object.entries(row).map(([name, value]) => ({ name, value })),
    );
    if (typeof response.result === "number") row.id = response.result;
  }
  return connection;
};

const relate = (
  parentsRepo: CRUDRepository<Parent>,
  typesRepo: IReadonlyRepository<UserType>,
  childrenRepo: IReadonlyRepository<Child>,
) => {
  parentsRepo.addEnriched({ destinationProperty: "TypeName", sourceProperty: "Type", relatedKey: "Id", relatedProperty: "Name" }, typesRepo);
  parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
};

describe("CRUDRepository", () => {
  it("opens a closed connection on create and read", async () => {
    const connection = new MemoryDriver().connection();
    expect(connection.isOpen).toBe(false);
    const created = await new CRUDRepository(connection, {}).create({ id: 1, name: "Ada" });
    expect(connection.isOpen).toBe(true);
    expect(created.id).toBe(1);
    const closed = new MemoryDriver().connection();
    expect(await collectAsync(new ReadonlyRepository(closed, {}).read())).toEqual([]);
    expect(closed.isOpen).toBe(true);
  });

  it("update keeps an explicit empty string on a nullable column", async () => {
    const connection = new MemoryDriver().connection();
    const repo = new CRUDRepository(connection, {
      schema: new Schema({
        id: { type: "integer", nullable: false, hasDefault: false },
        note: { type: "string", nullable: true, hasDefault: false },
      }),
      updateProperties: ["note"],
    });
    await repo.create({ id: 1, note: "side" });
    await repo.update({ id: 1, note: "" });
    expect((await repo.readSingle())?.note).toBe("");
  });

  it("round-trips string and object dictionaries", async () => {
    const connection = await setup();
    const hostsRepo = repo(Host, connection);
    const settingsRepo = repo(Setting, connection, undefined, settingSchema);
    const prefsRepo = repo(PrefRow, connection, undefined, prefSchema);
    hostsRepo.addEnriched(
      { destinationProperty: "Settings", sourceProperty: "Id", relatedKey: "ParentId", relatedProperty: "Value", dictionaryKey: "Name", type: "dictionary" },
      settingsRepo,
    );
    hostsRepo.addEnriched(
      { destinationProperty: "Prefs", sourceProperty: "Id", relatedKey: "ParentId", dictionaryKey: "Name", type: "dictionary" },
      prefsRepo,
    );
    const created = await hostsRepo.create(
      Object.assign(new Host(), {
        Label: "ada",
        Settings: { theme: "dark", density: "comfortable" },
        Prefs: {
          home: Object.assign(new Pref(), { Locale: "en-GB", Timezone: "Europe/London" }),
          travel: Object.assign(new Pref(), { Locale: "en-US", Timezone: "America/New_York" }),
        },
      }),
    );
    expect(created.Id).toBeGreaterThan(0);
    const loaded = await hostsRepo.readSingle();
    expect(loaded?.Settings).toEqual({ theme: "dark", density: "comfortable" });
    expect(loaded?.Prefs.home.Locale).toBe("en-GB");
    expect(loaded?.Prefs.home.Timezone).toBe("Europe/London");
    expect(loaded?.Prefs.travel.Locale).toBe("en-US");
    expect(loaded?.Prefs.travel.Timezone).toBe("America/New_York");
    await hostsRepo.update(
      Object.assign(new Host(), {
        Id: created.Id,
        Label: "ada",
        Settings: { theme: "light", locale: "en" },
        Prefs: {
          home: Object.assign(new Pref(), { Locale: "en-GB", Timezone: "Europe/Paris" }),
          work: Object.assign(new Pref(), { Locale: "en-US", Timezone: "America/New_York" }),
        },
      }),
    );
    const updated = await hostsRepo.readSingle();
    expect(updated?.Settings).toEqual({ theme: "light", locale: "en" });
    expect(updated?.Prefs.home.Locale).toBe("en-GB");
    expect(updated?.Prefs.home.Timezone).toBe("Europe/Paris");
    expect(updated?.Prefs.work.Locale).toBe("en-US");
    expect(updated?.Prefs.work.Timezone).toBe("America/New_York");
    expect(updated?.Prefs.travel).toBeUndefined();
  });

  it("reads the Value column for a string dictionary without relatedProperty", async () => {
    const connection = await setup();
    const hostsRepo = repo(Host, connection);
    const settingsRepo = repo(NotedSetting, connection, undefined, new Schema({
      Id: { type: "integer", nullable: false, hasDefault: false, isId: true },
      ParentId: { type: "integer", nullable: false, hasDefault: false },
      Name: { type: "string", nullable: false, hasDefault: false },
      Note: { type: "string", nullable: false, hasDefault: false },
      Value: { type: "string", nullable: false, hasDefault: false },
    }));
    const host = await hostsRepo.create(Object.assign(new Host(), { Label: "ada" }));
    expect(host.Id).toBeGreaterThan(0);
    await settingsRepo.create(Object.assign(new NotedSetting(), {
      ParentId: host.Id,
      Name: "theme",
      Note: "side",
      Value: "dark",
    }));
    hostsRepo.addEnriched(
      { destinationProperty: "Settings", sourceProperty: "Id", relatedKey: "ParentId", relatedProperty: "Value", dictionaryKey: "Name", type: "dictionary" },
      settingsRepo,
    );
    const loaded = await hostsRepo.readSingle();
    expect(loaded?.Settings.theme).toBe("dark");
  });

  it("creates children, stamps FK, and skips select", async () => {
    const connection = await setup();
    const parentsRepo = repo(Parent, connection);
    const typesRepo = repo(UserType, connection);
    const childrenRepo = repo(Child, connection);
    const type = await typesRepo.create(Object.assign(new UserType(), { Name: "person" }));
    expect(type.Id).toBeGreaterThan(0);
    relate(parentsRepo, typesRepo, childrenRepo);
    const created = await parentsRepo.create(Object.assign(new Parent(), {
      Type: Object.assign(new UserType(), { Id: type.Id }),
      Children: [
        Object.assign(new Child(), { Label: "a" }),
        Object.assign(new Child(), { Label: "b" }),
      ],
    }));
    expect(created.Id).toBeGreaterThan(0);
    const parent = (await collectAsync(parentsRepo.read()))[0];
    const children = await collectAsync(childrenRepo.read());
    expect(parent?.Id).toBe(created.Id);
    expect(children).toHaveLength(2);
    expect(children.every((child) => child.ParentId === parent?.Id)).toBe(true);
    expect(children.map((child) => child.Label)).toEqual(["a", "b"]);
    expect((await typesRepo.readSingle())?.Name).toBe("person");
  });

  it("applies generated parent id before child FKs", async () => {
    const connection = await setup();
    const parentsRepo = repo(Parent, connection);
    const childrenRepo = repo(Child, connection);
    parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
    const created = await parentsRepo.create(Object.assign(new Parent(), {
      Children: [Object.assign(new Child(), { Label: "n" })],
    }));
    expect(created.Id).toBeGreaterThan(0);
    const parent = await parentsRepo.readSingle();
    const child = await childrenRepo.readSingle();
    expect(parent?.Id).toBe(created.Id);
    expect(child?.ParentId).toBe(parent?.Id);
  });

  it("createChildren requires parent id and does not create", async () => {
    const connection = await setup();
    const childrenRepo = repo(Child, connection);
    await expect(
      new DefaultCreateEnrichmentStrategy<Parent>().createChildren(
        childrenRepo,
        { destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" },
        Object.assign(new Parent(), { Children: [Object.assign(new Child(), { Label: "a" })] }),
      ),
    ).rejects.toThrow(/requires "Id"/);
    expect(await collectAsync(childrenRepo.read())).toEqual([]);
  });

  it("createChildren stamps parent id and creates", async () => {
    const connection = await setup();
    const childrenRepo = repo(Child, connection);
    await new DefaultCreateEnrichmentStrategy<Parent>().createChildren(
      childrenRepo,
      { destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" },
      Object.assign(new Parent(), { Id: 7, Children: [Object.assign(new Child(), { Label: "a" })] }),
    );
    const child = (await collectAsync(childrenRepo.read()))[0];
    expect(child?.ParentId).toBe(7);
    expect(child?.Label).toBe("a");
  });

  it("update replace-syncs children", async () => {
    const connection = await setup();
    const parentsRepo = repo(Parent, connection);
    const childrenRepo = repo(Child, connection);
    const parent = await parentsRepo.create(new Parent());
    expect(parent.Id).toBeGreaterThan(0);
    const kept = await childrenRepo.create(Object.assign(new Child(), { ParentId: parent.Id, Label: "a" }));
    expect(kept.Id).toBeGreaterThan(0);
    const dropped = await childrenRepo.create(Object.assign(new Child(), { ParentId: parent.Id, Label: "b" }));
    expect(dropped.Id).toBeGreaterThan(0);
    parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
    const updated = await parentsRepo.update(Object.assign(new Parent(), {
      Id: parent.Id,
      Children: [
        Object.assign(new Child(), { Id: kept.Id, Label: "aa" }),
        Object.assign(new Child(), { Label: "c" }),
      ],
    }));
    expect(updated.rowsAffected).toBe(1);
    const children = await collectAsync(childrenRepo.read());
    expect(children).toHaveLength(2);
    expect(children.find((child) => child.Id === kept?.Id)?.Label).toBe("aa");
    expect(children.find((child) => child.Id !== kept?.Id)?.Label).toBe("c");
    expect(children.every((child) => child.ParentId === parent?.Id)).toBe(true);
  });

  it("cascade update deletes children and recreates", async () => {
    const connection = await setup();
    const parentsRepo = repo(
      Parent,
      connection,
      new DefaultWriteEnrichmentStrategy(undefined, new CascadeDeleteUpdateEnrichmentStrategy()),
    );
    const childrenRepo = repo(Child, connection);
    const notesRepo = repo(Note, connection);
    const parent = await parentsRepo.create(new Parent());
    expect(parent.Id).toBeGreaterThan(0);
    const child = await childrenRepo.create(Object.assign(new Child(), { ParentId: parent.Id, Label: "a" }));
    expect(child.Id).toBeGreaterThan(0);
    const other = await childrenRepo.create(Object.assign(new Child(), { Label: "other" }));
    expect(other.Id).toBeGreaterThan(0);
    const note = await notesRepo.create(Object.assign(new Note(), { ChildId: child.Id, Text: "n" }));
    expect(note.Id).toBeGreaterThan(0);
    childrenRepo.addEnriched({ destinationProperty: "Notes", sourceProperty: "Id", relatedKey: "ChildId", type: "list" }, notesRepo);
    parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
    const updated = await parentsRepo.update(Object.assign(new Parent(), {
      Id: parent.Id,
      Children: [Object.assign(new Child(), { Id: child.Id, Label: "fresh" })],
    }));
    expect(updated.rowsAffected).toBe(1);
    const created = (await collectAsync(childrenRepo.read())).find((row) => row.Label === "fresh");
    expect(created?.Id).toBe(child?.Id);
    expect(created?.Label).toBe("fresh");
    expect(created?.ParentId).toBe(parent?.Id);
    expect(await collectAsync(notesRepo.read())).toEqual([]);
  });

  it("cascade update replaces links and keeps related rows", async () => {
    const connection = await setup();
    const parentsRepo = repo(
      Tagged,
      connection,
      new DefaultWriteEnrichmentStrategy(undefined, new CascadeDeleteUpdateEnrichmentStrategy()),
    );
    const tagsRepo = repo(Tag, connection);
    const linksRepo = repo(ParentTag, connection);
    const parent = await parentsRepo.create(new Tagged());
    expect(parent.Id).toBeGreaterThan(0);
    const keep = await tagsRepo.create(Object.assign(new Tag(), { Name: "keep" }));
    expect(keep.Id).toBeGreaterThan(0);
    const drop = await tagsRepo.create(Object.assign(new Tag(), { Name: "drop" }));
    expect(drop.Id).toBeGreaterThan(0);
    const oldLink = await linksRepo.create(Object.assign(new ParentTag(), { ParentId: parent.Id, TagId: keep.Id }));
    expect(oldLink.Id).toBeGreaterThan(0);
    const droppedLink = await linksRepo.create(Object.assign(new ParentTag(), { ParentId: parent.Id, TagId: drop.Id }));
    expect(droppedLink.Id).toBeGreaterThan(0);
    const leftover = await linksRepo.create(Object.assign(new ParentTag(), { TagId: keep.Id }));
    expect(leftover.Id).toBeGreaterThan(0);
    parentsRepo.addLinked(
      { destinationProperty: "Tags", sourceProperty: "Id", relatedKey: "Id", association: { parent: "ParentId", related: "TagId" } },
      tagsRepo,
      linksRepo,
    );
    const updated = await parentsRepo.update(Object.assign(new Tagged(), {
      Id: parent.Id,
      Label: "p",
      Tags: [Object.assign(new Tag(), { Id: keep.Id })],
    }));
    expect(updated.rowsAffected).toBe(1);
    const links = (await collectAsync(linksRepo.read())).filter((link) => link.ParentId === parent.Id);
    expect(links).toHaveLength(1);
    expect(links[0]?.TagId).toBe(keep.Id);
    expect(links[0]?.ParentId).toBe(parent.Id);
    expect(links[0]?.Id).not.toBe(oldLink?.Id);
    expect(await collectAsync(tagsRepo.read())).toHaveLength(2);
  });

  it("delete cascades children then parent", async () => {
    const connection = await setup();
    const parentsRepo = repo(Parent, connection);
    const childrenRepo = repo(Child, connection);
    const notesRepo = repo(Note, connection);
    const parent = await parentsRepo.create(new Parent());
    expect(parent.Id).toBeGreaterThan(0);
    const child = await childrenRepo.create(Object.assign(new Child(), { ParentId: parent.Id, Label: "a" }));
    expect(child.Id).toBeGreaterThan(0);
    const note = await notesRepo.create(Object.assign(new Note(), { ChildId: child.Id, Text: "n" }));
    expect(note.Id).toBeGreaterThan(0);
    const other = await notesRepo.create(Object.assign(new Note(), { Text: "other" }));
    expect(other.Id).toBeGreaterThan(0);
    childrenRepo.addEnriched({ destinationProperty: "Notes", sourceProperty: "Id", relatedKey: "ChildId", type: "list" }, notesRepo);
    parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
    const removed = await parentsRepo.delete(Object.assign(new Parent(), { Id: parent.Id }));
    expect(removed.rowsAffected).toBe(1);
    expect(await collectAsync(parentsRepo.read())).toEqual([]);
    expect(await collectAsync(childrenRepo.read())).toEqual([]);
    expect((await notesRepo.readSingle())?.Text).toBe("other");
  });

  it("requireOneRow update does not write children when the parent misses", async () => {
    const connection = await setup();
    const parentsRepo = repo(Parent, connection);
    const childrenRepo = repo(Child, connection);
    const parent = await parentsRepo.create(new Parent());
    const kept = await childrenRepo.create(Object.assign(new Child(), { ParentId: parent.Id, Label: "a" }));
    parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
    await expect(parentsRepo.update(
      Object.assign(new Parent(), { Id: parent.Id, Children: [Object.assign(new Child(), { Label: "stale" })] }),
      new Where("Id", eq, -1),
      { requireOneRow: true },
    )).rejects.toThrow(/Update affected 0 rows/);
    expect((await collectAsync(childrenRepo.read())).map((child) => child.Label)).toEqual(["a"]);
    expect((await collectAsync(childrenRepo.read()))[0]?.Id).toBe(kept.Id);
  });

  it("requireOneRow update still replace-syncs children when the parent matches", async () => {
    const connection = await setup();
    const parentsRepo = repo(Parent, connection);
    const childrenRepo = repo(Child, connection);
    const parent = await parentsRepo.create(new Parent());
    const kept = await childrenRepo.create(Object.assign(new Child(), { ParentId: parent.Id, Label: "a" }));
    parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
    const updated = await parentsRepo.update(
      Object.assign(new Parent(), {
        Id: parent.Id,
        Children: [
          Object.assign(new Child(), { Id: kept.Id, Label: "aa" }),
          Object.assign(new Child(), { Label: "c" }),
        ],
      }),
      new Where("Id", eq, parent.Id),
      { requireOneRow: true },
    );
    expect(updated.rowsAffected).toBe(1);
    const children = await collectAsync(childrenRepo.read());
    expect(children).toHaveLength(2);
    expect(children.find((child) => child.Id === kept.Id)?.Label).toBe("aa");
  });

  it("requireOneRow delete rolls back children when the parent misses", async () => {
    const connection = await setup();
    const parentsRepo = repo(Parent, connection);
    const childrenRepo = repo(Child, connection);
    const parent = await parentsRepo.create(new Parent());
    await childrenRepo.create(Object.assign(new Child(), { ParentId: parent.Id, Label: "a" }));
    parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
    await expect(parentsRepo.delete(
      Object.assign(new Parent(), { Id: parent.Id }),
      new Where("Id", eq, -1),
      { requireOneRow: true },
    )).rejects.toThrow(/Delete affected 0 rows/);
    expect((await collectAsync(parentsRepo.read()))[0]?.Id).toBe(parent.Id);
    expect((await collectAsync(childrenRepo.read()))[0]?.Label).toBe("a");
  });

  it("requireOneRow delete removes children when the parent matches", async () => {
    const connection = await setup();
    const parentsRepo = repo(Parent, connection);
    const childrenRepo = repo(Child, connection);
    const parent = await parentsRepo.create(new Parent());
    await childrenRepo.create(Object.assign(new Child(), { ParentId: parent.Id, Label: "a" }));
    parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
    const removed = await parentsRepo.delete(
      Object.assign(new Parent(), { Id: parent.Id }),
      new Where("Id", eq, parent.Id),
      { requireOneRow: true },
    );
    expect(removed.rowsAffected).toBe(1);
    expect(await collectAsync(parentsRepo.read())).toEqual([]);
    expect(await collectAsync(childrenRepo.read())).toEqual([]);
  });

  it("update without requireOneRow still writes children when the parent misses", async () => {
    const connection = await setup();
    const parentsRepo = repo(Parent, connection);
    const childrenRepo = repo(Child, connection);
    const parent = await parentsRepo.create(new Parent());
    await childrenRepo.create(Object.assign(new Child(), { ParentId: parent.Id, Label: "a" }));
    parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
    const updated = await parentsRepo.update(
      Object.assign(new Parent(), { Id: parent.Id, Children: [Object.assign(new Child(), { Label: "stale" })] }),
      new Where("Id", eq, -1),
    );
    expect(updated.rowsAffected).toBe(0);
    expect((await collectAsync(childrenRepo.read()))[0]?.Label).toBe("stale");
  });

  it("two-argument update on ICRUDRepository still writes", async () => {
    const connection = await setup();
    const namedRepo: ICRUDRepository<Named> = repo(Named, connection);
    const created = await namedRepo.create(Object.assign(new Named(), { TypeName: "a" }));
    created.TypeName = "b";
    const updated = await namedRepo.update(created);
    expect(updated.rowsAffected).toBe(1);
    expect((await namedRepo.readSingleById(created.Id))?.TypeName).toBe("b");
  });

  it("delete strategy can skip children", async () => {
    const connection = await setup();
    const childrenRepo = repo(Child, connection);
    const parentsRepo = repo(Parent, connection, new DefaultWriteEnrichmentStrategy(new SkipDelete()));
    const parent = await parentsRepo.create(new Parent());
    expect(parent.Id).toBeGreaterThan(0);
    const child = await childrenRepo.create(Object.assign(new Child(), { ParentId: parent.Id, Label: "a" }));
    expect(child.Id).toBeGreaterThan(0);
    parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
    const removed = await parentsRepo.delete(Object.assign(new Parent(), { Id: parent.Id }));
    expect(removed.rowsAffected).toBe(1);
    expect(await collectAsync(parentsRepo.read())).toEqual([]);
    expect((await childrenRepo.readSingle())?.Label).toBe("a");
  });

  it("writes nested many and skips nested select", async () => {
    const connection = await setup();
    const parentsRepo = repo(Parent, connection);
    const childrenRepo = repo(Child, connection);
    const notesRepo = repo(Note, connection);
    const childTypesRepo = repo(UserType, connection);
    const home = await childTypesRepo.create(Object.assign(new UserType(), { Name: "home" }));
    expect(home.Id).toBeGreaterThan(0);
    childrenRepo.addEnriched({ destinationProperty: "TypeName", sourceProperty: "Type", relatedKey: "Id", relatedProperty: "Name" }, childTypesRepo);
    childrenRepo.addEnriched({ destinationProperty: "Notes", sourceProperty: "Id", relatedKey: "ChildId", type: "list" }, notesRepo);
    parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
    const created = await parentsRepo.create(Object.assign(new Parent(), {
      Children: [Object.assign(new Child(), {
        Type: Object.assign(new UserType(), { Id: home.Id }),
        Label: "a",
        Notes: [Object.assign(new Note(), { Text: "hi" })],
      })],
    }));
    expect(created.Id).toBeGreaterThan(0);
    const note = await notesRepo.readSingle();
    const child = await childrenRepo.readSingle();
    expect(note?.Text).toBe("hi");
    expect(note?.ChildId).toBe(child?.Id);
    expect((await childTypesRepo.readSingle())?.Name).toBe("home");
  });

  it("throws when many via is readonly", async () => {
    const connection = await setup();
    const parentsRepo = repo(Parent, connection);
    parentsRepo.addEnriched(
      { destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" },
      read(Child, connection),
    );
    await expect(parentsRepo.create(Object.assign(new Parent(), {
      Children: [Object.assign(new Child(), { Label: "a" })],
    }))).rejects.toThrow(/Children/);
  });

  it("create-copies-nested-object-id", async () => {
    const connection = await setup();
    const schema = new Schema({
      Id: { type: "integer", nullable: false, hasDefault: false, isId: true },
      Name: { type: "string", nullable: false, hasDefault: false },
    });
    const options = {
      type: Category,
      propertyMappings: columns,
      ids: ["Id"] as string[],
      schema,
      readProperties: ["Id", "ParentId", "Name"],
    };
    const categories = new CRUDRepository<Category>(connection, options);
    const root = await categories.create(Object.assign(new Category(), { Name: "food" }));
    categories.addEnriched(
      { destinationProperty: "Parent", sourceProperty: "ParentId", relatedKey: "Id" },
      new CRUDRepository<Category>(connection, options),
    );
    await categories.create(Object.assign(new Category(), { Name: "fruit", Parent: Object.assign(new Category(), { Id: root.Id }) }));
    const loaded = (await collectAsync(categories.read())).find((item) => item.Name === "fruit");
    expect(loaded?.Parent?.Id).toBe(root.Id);
  });

  it("create-resolves-lookup-name", async () => {
    const texts: string[] = [];
    const connection = new RecordingConnection(await setup(), texts);
    const typesRepo = repo(UserType, connection);
    const parentsRepo = repo(Parent, connection);
    await typesRepo.create(Object.assign(new UserType(), { Name: "work" }));
    parentsRepo.addEnriched({ destinationProperty: "TypeName", sourceProperty: "Type", relatedKey: "Id", relatedProperty: "Name" }, typesRepo);
    const created = await parentsRepo.create(Object.assign(new Parent(), { TypeName: "work" }));
    expect(created.Id).toBeGreaterThan(0);
    expect(created.TypeName).toBe("work");
    expect((await parentsRepo.readSingle())?.TypeName).toBe("work");
    const insert = texts.filter((text) => text.startsWith("INSERT INTO Parent "));
    expect(insert).toHaveLength(1);
    expect(columnList(insert[0]!).filter((name) => name === "type_id")).toEqual(["type_id"]);
  });

  it("update-resolves-lookup-name", async () => {
    const connection = await setup();
    const typesRepo = repo(UserType, connection);
    const parentsRepo = repo(Parent, connection);
    const home = await typesRepo.create(Object.assign(new UserType(), { Name: "home" }));
    await typesRepo.create(Object.assign(new UserType(), { Name: "work" }));
    parentsRepo.addEnriched({ destinationProperty: "TypeName", sourceProperty: "Type", relatedKey: "Id", relatedProperty: "Name" }, typesRepo);
    const created = await parentsRepo.create(Object.assign(new Parent(), { Type: Object.assign(new UserType(), { Id: home.Id }) }));
    await parentsRepo.update(Object.assign(new Parent(), { Id: created.Id, TypeName: "work" }));
    expect((await parentsRepo.readSingle())?.TypeName).toBe("work");
  });

  it("create-keeps-existing-lookup-key", async () => {
    const connection = await setup();
    const typesRepo = repo(UserType, connection);
    const parentsRepo = repo(Parent, connection);
    const home = await typesRepo.create(Object.assign(new UserType(), { Name: "home" }));
    await typesRepo.create(Object.assign(new UserType(), { Name: "work" }));
    parentsRepo.addEnriched({ destinationProperty: "TypeName", sourceProperty: "Type", relatedKey: "Id", relatedProperty: "Name" }, typesRepo);
    await parentsRepo.create(Object.assign(new Parent(), { Type: Object.assign(new UserType(), { Id: home.Id }), TypeName: "work" }));
    expect((await parentsRepo.readSingle())?.TypeName).toBe("home");
    expect((await collectAsync(typesRepo.read())).length).toBe(2);
  });

  it("create-throws-when-two-keys-map-to-one-column", async () => {
    const connection = new MemoryDriver().connection();
    const repo = new CRUDRepository(connection, {
      propertyMappings: new DictionaryMapper([
        ["left", "slot"],
        ["right", "slot"],
      ]),
    });
    await expect(repo.create({ id: 1, left: 1, right: 2 })).rejects.toThrow(/slot/);
  });

  it("create-resolves-lookup-name-without-source-property", async () => {
    const connection = await setup();
    const typesRepo = repo(UserType, connection);
    const parentsRepo = repo(Named, connection);
    await typesRepo.create(Object.assign(new UserType(), { Name: "work" }));
    parentsRepo.addEnriched({ destinationProperty: "TypeName", sourceProperty: "Type", relatedKey: "Id", relatedProperty: "Name" }, typesRepo);
    const created = await parentsRepo.create(Object.assign(new Named(), { TypeName: "work" }));
    expect(created.Id).toBeGreaterThan(0);
    expect(created.TypeName).toBe("work");
    expect((await parentsRepo.readSingle())?.TypeName).toBe("work");
  });

  it("create-unknown-lookup-name-throws", async () => {
    const connection = await setup();
    const typesRepo = repo(UserType, connection);
    const parentsRepo = repo(Parent, connection);
    parentsRepo.addEnriched({ destinationProperty: "TypeName", sourceProperty: "Type", relatedKey: "Id", relatedProperty: "Name" }, typesRepo);
    await expect(parentsRepo.create(Object.assign(new Parent(), { TypeName: "missing" }))).rejects.toThrow(/TypeName/);
  });

  it("create-missing-required-lookup-throws", async () => {
    const connection = await setup();
    const typesRepo = repo(UserType, connection);
    const parentsRepo = new CRUDRepository<Parent>(connection, {
      type: Parent,
      propertyMappings: columns,
      ids: ["Id"],
      schema: new Schema({
        Id: { type: "integer", nullable: false, hasDefault: false, isId: true },
        TypeName: { type: "string", nullable: false, hasDefault: false },
      }),
    });
    parentsRepo.addEnriched({ destinationProperty: "TypeName", sourceProperty: "Type", relatedKey: "Id", relatedProperty: "Name" }, typesRepo);
    await expect(parentsRepo.create(new Parent())).rejects.toThrow(/TypeName/);
  });

  it("create-missing-nullable-lookup-skips", async () => {
    const connection = await setup();
    const typesRepo = repo(UserType, connection);
    const parentsRepo = new CRUDRepository<Parent>(connection, {
      type: Parent,
      propertyMappings: columns,
      ids: ["Id"],
      schema: new Schema({
        Id: { type: "integer", nullable: false, hasDefault: false, isId: true },
        TypeName: { type: "string", nullable: true, hasDefault: false },
      }),
    });
    parentsRepo.addEnriched({ destinationProperty: "TypeName", sourceProperty: "Type", relatedKey: "Id", relatedProperty: "Name" }, typesRepo);
    const created = await parentsRepo.create(new Parent());
    expect(created.Id).toBeGreaterThan(0);
  });

  it("nested-child-resolves-lookup-name", async () => {
    const connection = await setup();
    const parentsRepo = repo(Parent, connection);
    const childrenRepo = repo(Child, connection);
    const childTypesRepo = repo(UserType, connection);
    await childTypesRepo.create(Object.assign(new UserType(), { Name: "home" }));
    childrenRepo.addEnriched({ destinationProperty: "TypeName", sourceProperty: "Type", relatedKey: "Id", relatedProperty: "Name" }, childTypesRepo);
    parentsRepo.addEnriched({ destinationProperty: "Children", sourceProperty: "Id", relatedKey: "ParentId", type: "list" }, childrenRepo);
    await parentsRepo.create(Object.assign(new Parent(), {
      Children: [Object.assign(new Child(), { TypeName: "home", Label: "a" })],
    }));
    const child = await childrenRepo.readSingle();
    expect(child?.Label).toBe("a");
    expect(child?.TypeName).toBe("home");
  });

  it("get still enriches", async () => {
    const org: Seed = { name: "org" };
    const typesConnection = await setup([org]);
    const parent: Seed = { type_id: org.id };
    const connection = await setup([parent]);
    const parentsRepo = repo(Parent, connection);
    const childrenConnection = await setup([{ parent_id: parent.id, label: "a" }]);
    relate(
      parentsRepo,
      read(UserType, typesConnection),
      read(Child, childrenConnection),
    );
    const item = await parentsRepo.readSingle();
    expect(item?.TypeName).toBe("org");
    expect(item?.Children.map((child) => child.Label)).toEqual(["a"]);
  });
});

const columnList = (sql: string): string[] => {
  const open = sql.indexOf("(");
  const close = sql.indexOf(")", open + 1);
  return sql.slice(open + 1, close).split(", ").filter((name) => name.length > 0);
};

class RecordingConnection implements IConnection {
  constructor(
    private readonly inner: IConnection,
    private readonly texts: string[],
  ) {}

  get provider(): string {
    return this.inner.provider;
  }

  get isOpen(): boolean {
    return this.inner.isOpen;
  }

  createCommand = (): ICommand => new RecordingCommand(this.inner.createCommand(), this.texts);

  open = (): Promise<void> => this.inner.open();

  close = (): Promise<void> => this.inner.close();

  startTransaction = (isolation?: Parameters<IConnection["startTransaction"]>[0]): ReturnType<IConnection["startTransaction"]> =>
    this.inner.startTransaction(isolation);

  [Symbol.asyncDispose] = (): Promise<void> => this.inner[Symbol.asyncDispose]();
}

class RecordingCommand implements ICommand {
  constructor(
    private readonly inner: ICommand,
    private readonly texts: string[],
  ) {}

  get connection(): IConnection {
    return this.inner.connection;
  }

  get schema() {
    return this.inner.schema;
  }

  set schema(value) {
    this.inner.schema = value;
  }

  addMiddleware(middleware: ICommandMiddleware): this {
    this.inner.addMiddleware(middleware);
    return this;
  }

  executeReader = (text: string, parameters?: Parameter[]): ReturnType<ICommand["executeReader"]> =>
    this.inner.executeReader(text, parameters);

  execute = (text: string, parameters?: Parameter[]): ReturnType<ICommand["execute"]> =>
    this.inner.execute(text, parameters);

  executeNative = (text: Native, parameters?: Parameter[]): ReturnType<ICommand["executeNative"]> =>
    this.inner.executeNative(text, parameters);

  executeReaderNative = (text: Native, parameters?: Parameter[]): ReturnType<ICommand["executeReaderNative"]> =>
    this.inner.executeReaderNative(text, parameters);

  executeStatement = (statement: IStatement, parameters?: Parameter[]): ReturnType<ICommand["execute"]> => {
    this.texts.push(DefaultStatementTextRenderer.instance.render(statement));
    return this.inner.executeStatement?.(statement, parameters) ?? this.inner.executeNative(new Native(DefaultStatementTextRenderer.instance.render(statement)), parameters);
  };

  executeReaderStatement = (statement: IStatement, parameters?: Parameter[]): ReturnType<ICommand["executeReader"]> =>
    this.inner.executeReaderStatement?.(statement, parameters) ??
    this.inner.executeReaderNative(new Native(DefaultStatementTextRenderer.instance.render(statement)), parameters);
}
