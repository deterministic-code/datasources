import { describe, expect, it } from "vitest";
import {
  ChangeCasingMapper,
  CRUDRepository,
  Datasource,
  Native,
  Operator,
  Schema,
  Where,
} from "@deterministic-code/datasources";
import { collectAsync } from "../../../datasources/src/collectAsync.ts";
import { SqliteDriver } from "../src/SqliteDriver.ts";

class Play {
  Id = 0;
  Finished: string | undefined;
  Users: PlayUser[] = [];
  UserEvents: PlayUserEvent[] = [];
}

class PlayUser {
  Id = 0;
  PlayId = 0;
  UserId = 0;
  Settings: Record<string, string> = {};
  Events: PlayUserEvent[] = [];
}

class PlayUserSetting {
  Id = 0;
  Uuid = "";
  PlayId = 0;
  UserId = 0;
  Name = "";
  Value = "";
}

class PlayUserEvent {
  Id = 0;
  Uuid = "";
  Created = "";
  PlayId = 0;
  UserId = 0;
  Name = "";
}

const snake = new ChangeCasingMapper("pascalCase", "snakeCase");

const playSchema = new Schema({
  Id: { type: "integer", nullable: false, hasDefault: false, isId: true },
  Finished: { type: "string", nullable: true, hasDefault: false },
});

const userSchema = new Schema({
  Id: { type: "integer", nullable: false, hasDefault: false, isId: true },
  PlayId: { type: "integer", nullable: false, hasDefault: false },
  UserId: { type: "integer", nullable: false, hasDefault: false },
});

const settingSchema = new Schema({
  Id: { type: "integer", nullable: false, hasDefault: false, isId: true },
  Uuid: { type: "uuid", nullable: false, hasDefault: false },
  PlayId: { type: "integer", nullable: false, hasDefault: false },
  UserId: { type: "integer", nullable: false, hasDefault: false },
  Name: { type: "string", nullable: false, hasDefault: false },
  Value: { type: "string", nullable: false, hasDefault: false },
});

const eventSchema = new Schema({
  Id: { type: "integer", nullable: false, hasDefault: false, isId: true },
  Uuid: { type: "uuid", nullable: false, hasDefault: false },
  Created: { type: "datetime", nullable: false, hasDefault: false },
  PlayId: { type: "integer", nullable: false, hasDefault: false },
  UserId: { type: "integer", nullable: false, hasDefault: false },
  Name: { type: "string", nullable: false, hasDefault: false },
});

describe("nested child update", () => {
  it("keeps nested dictionary and list ids when a parent column changes", async () => {
    const ds = new Datasource("sqlite", new SqliteDriver(), { DATASOURCE_URL: "sqlite:///:memory:" });
    const connection = await ds.createConnection();
    await connection.open();
    const command = connection.createCommand();
    await command.executeNative(new Native("CREATE TABLE plays (id INTEGER PRIMARY KEY AUTOINCREMENT, finished TEXT)"));
    await command.executeNative(new Native("CREATE TABLE play_users (id INTEGER PRIMARY KEY AUTOINCREMENT, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL)"));
    await command.executeNative(new Native("CREATE TABLE play_user_settings (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL, name TEXT NOT NULL, value TEXT NOT NULL)"));
    await command.executeNative(new Native("CREATE TABLE play_user_events (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT, created TEXT, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL, name TEXT NOT NULL)"));
    const plays = new CRUDRepository(connection, { type: Play, entity: "plays", ids: ["Id"], propertyMappings: snake, schema: playSchema, readProperties: ["Id", "Finished"] });
    const users = new CRUDRepository(connection, { type: PlayUser, entity: "play_users", ids: ["Id"], propertyMappings: snake, schema: userSchema, readProperties: ["Id", "PlayId", "UserId"] });
    const settings = new CRUDRepository(connection, { type: PlayUserSetting, entity: "play_user_settings", ids: ["Id"], propertyMappings: snake, schema: settingSchema, readProperties: ["Id", "Uuid", "PlayId", "UserId", "Name", "Value"] });
    const events = new CRUDRepository(connection, { type: PlayUserEvent, entity: "play_user_events", ids: ["Id"], propertyMappings: snake, schema: eventSchema, readProperties: ["Id", "Uuid", "Created", "PlayId", "UserId", "Name"] });
    const play = await plays.create(Object.assign(new Play(), { Finished: "open" }));
    const settingIds: number[] = [];
    const settingUuids: string[] = [];
    const eventIds: number[] = [];
    const eventUuids: string[] = [];
    for (const userId of [11, 12]) {
      await users.create(Object.assign(new PlayUser(), { PlayId: play.Id, UserId: userId }));
      for (const [name, value] of [["theme", "dark"], ["lives", "3"]] as const) {
        const row = await settings.create(Object.assign(new PlayUserSetting(), {
          PlayId: play.Id,
          UserId: userId,
          Name: name,
          Value: value,
          Uuid: `set-${userId}-${name}`,
        }));
        settingIds.push(row.Id);
        settingUuids.push(row.Uuid);
      }
      const ev = await events.create(Object.assign(new PlayUserEvent(), {
        PlayId: play.Id,
        UserId: userId,
        Name: "join",
        Uuid: `evt-${userId}`,
        Created: "2020-01-01T00:00:00Z",
      }));
      eventIds.push(ev.Id);
      eventUuids.push(ev.Uuid);
    }
    users.addEnriched(
      {
        destinationProperty: "Settings",
        sourceProperty: "PlayId",
        relatedKey: "PlayId",
        relatedProperty: "Value",
        dictionaryKey: "Name",
        type: "dictionary",
        keys: [
          { sourceProperty: "PlayId", relatedKey: "PlayId" },
          { sourceProperty: "UserId", relatedKey: "UserId" },
        ],
      },
      settings,
    );
    users.addEnriched(
      {
        destinationProperty: "Events",
        sourceProperty: "PlayId",
        relatedKey: "PlayId",
        type: "list",
        keys: [
          { sourceProperty: "PlayId", relatedKey: "PlayId" },
          { sourceProperty: "UserId", relatedKey: "UserId" },
        ],
      },
      events,
    );
    plays.addEnriched({ destinationProperty: "Users", sourceProperty: "Id", relatedKey: "PlayId", type: "list" }, users);
    plays.addEnriched({ destinationProperty: "UserEvents", sourceProperty: "Id", relatedKey: "PlayId", type: "list" }, events);
    const loaded = await plays.readSingle(new Where(new Operator.Equals("Id", play.Id)));
    loaded!.Finished = "2026-01-01T00:00:00Z";
    await plays.update(loaded!);
    const storedSettings = await collectAsync(settings.read());
    const storedEvents = await collectAsync(events.read());
    expect(storedSettings).toHaveLength(4);
    expect(storedEvents).toHaveLength(2);
    expect(storedSettings.map((row) => row.Id).sort()).toEqual([...settingIds].sort());
    expect(storedSettings.map((row) => row.Uuid).sort()).toEqual([...settingUuids].sort());
    expect(storedEvents.map((row) => row.Id).sort()).toEqual([...eventIds].sort());
    expect(storedEvents.map((row) => row.Uuid).sort()).toEqual([...eventUuids].sort());
  });

  it("deletes a removed map key and inserts a new key", async () => {
    const { plays, settings } = await seeded();
    const theme = (await collectAsync(settings.read())).find((row) => row.Name === "theme" && row.UserId === 11)!;
    const play = await plays.readSingle(new Where(new Operator.Equals("Id", (await collectAsync(plays.read()))[0]!.Id)));
    play!.Finished = "2026-01-01T00:00:00Z";
    const user = play!.Users.find((row) => row.UserId === 11)!;
    user.Settings = { theme: "light", locale: "en" };
    await plays.update(play!);
    const userEleven = (await collectAsync(settings.read())).filter((row) => row.UserId === 11);
    expect(userEleven).toHaveLength(2);
    expect(userEleven.find((row) => row.Name === "theme")?.Id).toBe(theme.Id);
    expect(userEleven.find((row) => row.Name === "theme")?.Value).toBe("light");
    expect(userEleven.some((row) => row.Name === "locale")).toBe(true);
    expect(userEleven.some((row) => row.Name === "lives")).toBe(false);
  });

  it("deletes an event dropped from both lists", async () => {
    const { plays, events } = await seeded();
    const stored = await collectAsync(events.read());
    const dropId = stored[0]!.Id;
    const keepId = stored[1]!.Id;
    const play = await plays.readSingle(new Where(new Operator.Equals("Id", (await collectAsync(plays.read()))[0]!.Id)));
    play!.Finished = "2026-01-01T00:00:00Z";
    play!.UserEvents = play!.UserEvents.filter((row) => row.Id !== dropId);
    for (const user of play!.Users) user.Events = user.Events.filter((row) => row.Id !== dropId);
    await plays.update(play!);
    const remaining = await collectAsync(events.read());
    expect(remaining).toHaveLength(1);
    expect(remaining[0]?.Id).toBe(keepId);
  });
});

async function seeded() {
  const ds = new Datasource("sqlite", new SqliteDriver(), { DATASOURCE_URL: "sqlite:///:memory:" });
  const connection = await ds.createConnection();
  await connection.open();
  const command = connection.createCommand();
  await command.executeNative(new Native("CREATE TABLE plays (id INTEGER PRIMARY KEY AUTOINCREMENT, finished TEXT)"));
  await command.executeNative(new Native("CREATE TABLE play_users (id INTEGER PRIMARY KEY AUTOINCREMENT, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL)"));
  await command.executeNative(new Native("CREATE TABLE play_user_settings (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL, name TEXT NOT NULL, value TEXT NOT NULL)"));
  await command.executeNative(new Native("CREATE TABLE play_user_events (id INTEGER PRIMARY KEY AUTOINCREMENT, uuid TEXT, created TEXT, play_id INTEGER NOT NULL, user_id INTEGER NOT NULL, name TEXT NOT NULL)"));
  const plays = new CRUDRepository(connection, { type: Play, entity: "plays", ids: ["Id"], propertyMappings: snake, schema: playSchema, readProperties: ["Id", "Finished"] });
  const users = new CRUDRepository(connection, { type: PlayUser, entity: "play_users", ids: ["Id"], propertyMappings: snake, schema: userSchema, readProperties: ["Id", "PlayId", "UserId"] });
  const settings = new CRUDRepository(connection, { type: PlayUserSetting, entity: "play_user_settings", ids: ["Id"], propertyMappings: snake, schema: settingSchema, readProperties: ["Id", "Uuid", "PlayId", "UserId", "Name", "Value"] });
  const events = new CRUDRepository(connection, { type: PlayUserEvent, entity: "play_user_events", ids: ["Id"], propertyMappings: snake, schema: eventSchema, readProperties: ["Id", "Uuid", "Created", "PlayId", "UserId", "Name"] });
  const play = await plays.create(Object.assign(new Play(), { Finished: "open" }));
  for (const userId of [11, 12]) {
    await users.create(Object.assign(new PlayUser(), { PlayId: play.Id, UserId: userId }));
    for (const [name, value] of [["theme", "dark"], ["lives", "3"]] as const) {
      await settings.create(Object.assign(new PlayUserSetting(), {
        PlayId: play.Id,
        UserId: userId,
        Name: name,
        Value: value,
        Uuid: `set-${userId}-${name}`,
      }));
    }
    await events.create(Object.assign(new PlayUserEvent(), {
      PlayId: play.Id,
      UserId: userId,
      Name: "join",
      Uuid: `evt-${userId}`,
      Created: "2020-01-01T00:00:00Z",
    }));
  }
  users.addEnriched(
    {
      destinationProperty: "Settings",
      sourceProperty: "PlayId",
      relatedKey: "PlayId",
      relatedProperty: "Value",
      dictionaryKey: "Name",
      type: "dictionary",
      keys: [
        { sourceProperty: "PlayId", relatedKey: "PlayId" },
        { sourceProperty: "UserId", relatedKey: "UserId" },
      ],
    },
    settings,
  );
  users.addEnriched(
    {
      destinationProperty: "Events",
      sourceProperty: "PlayId",
      relatedKey: "PlayId",
      type: "list",
      keys: [
        { sourceProperty: "PlayId", relatedKey: "PlayId" },
        { sourceProperty: "UserId", relatedKey: "UserId" },
      ],
    },
    events,
  );
  plays.addEnriched({ destinationProperty: "Users", sourceProperty: "Id", relatedKey: "PlayId", type: "list" }, users);
  plays.addEnriched({ destinationProperty: "UserEvents", sourceProperty: "Id", relatedKey: "PlayId", type: "list" }, events);
  return { plays, settings, events };
}
