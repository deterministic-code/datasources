import { describe, expect, it } from "vitest";
import { MemoryDriver } from "@deterministic-code/datasources-memory";
import { collectAsync } from "./collectAsync.ts";
import { CRUDRepository } from "./CRUDRepository.ts";
import type { IConnection } from "./IConnection.ts";
import { ChangeCasingMapper } from "./mappers/ChangeCasingMapper.ts";
import { Schema } from "./Schema.ts";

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

const repo = <T extends object>(type: new () => T, connection: IConnection, schema?: Schema) =>
  new CRUDRepository<T>(connection, {
    type,
    propertyMappings: snake,
    ids: ["Id"],
    schema: schema ?? new Schema({
      Id: { type: "integer", nullable: false, hasDefault: false, isId: true },
    }),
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

const setup = async (): Promise<IConnection> => {
  const connection = new MemoryDriver().connection();
  await connection.open();
  return connection;
};

const nest = (
  plays: CRUDRepository<Play>,
  users: CRUDRepository<PlayUser>,
  settings: CRUDRepository<PlayUserSetting>,
  events: CRUDRepository<PlayUserEvent>,
) => {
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
};

const seed = async (
  plays: CRUDRepository<Play>,
  users: CRUDRepository<PlayUser>,
  settings: CRUDRepository<PlayUserSetting>,
  events: CRUDRepository<PlayUserEvent>,
) => {
  const play = await plays.create(new Play());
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
  return { play, settingIds, settingUuids, eventIds, eventUuids };
};

describe("nested child update", () => {
  it("keeps nested dictionary and list ids when a parent column changes", async () => {
    const connection = await setup();
    const plays = repo(Play, connection);
    const users = repo(PlayUser, connection);
    const settings = repo(PlayUserSetting, connection, settingSchema);
    const events = repo(PlayUserEvent, connection, eventSchema);
    const seeded = await seed(plays, users, settings, events);
    nest(plays, users, settings, events);
    const play = await plays.readSingleById(seeded.play.Id);
    play!.Finished = "2026-01-01T00:00:00Z";
    await plays.update(play!);
    const storedSettings = await collectAsync(settings.read());
    const storedEvents = await collectAsync(events.read());
    expect(storedSettings).toHaveLength(4);
    expect(storedEvents).toHaveLength(2);
    expect(storedSettings.map((row) => row.Id).sort()).toEqual([...seeded.settingIds].sort());
    expect(storedSettings.map((row) => row.Uuid).sort()).toEqual([...seeded.settingUuids].sort());
    expect(storedEvents.map((row) => row.Id).sort()).toEqual([...seeded.eventIds].sort());
    expect(storedEvents.map((row) => row.Uuid).sort()).toEqual([...seeded.eventUuids].sort());
  });

  it("deletes a removed map key and inserts a new key", async () => {
    const connection = await setup();
    const plays = repo(Play, connection);
    const users = repo(PlayUser, connection);
    const settings = repo(PlayUserSetting, connection, settingSchema);
    const events = repo(PlayUserEvent, connection, eventSchema);
    const seeded = await seed(plays, users, settings, events);
    nest(plays, users, settings, events);
    const theme = (await collectAsync(settings.read())).find((row) => row.Name === "theme" && row.UserId === 11)!;
    const play = await plays.readSingleById(seeded.play.Id);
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
    const connection = await setup();
    const plays = repo(Play, connection);
    const users = repo(PlayUser, connection);
    const settings = repo(PlayUserSetting, connection, settingSchema);
    const events = repo(PlayUserEvent, connection, eventSchema);
    const seeded = await seed(plays, users, settings, events);
    nest(plays, users, settings, events);
    const dropId = seeded.eventIds[0]!;
    const keepId = seeded.eventIds[1]!;
    const play = await plays.readSingleById(seeded.play.Id);
    play!.Finished = "2026-01-01T00:00:00Z";
    play!.UserEvents = play!.UserEvents.filter((row) => row.Id !== dropId);
    for (const user of play!.Users) user.Events = user.Events.filter((row) => row.Id !== dropId);
    await plays.update(play!);
    const stored = await collectAsync(events.read());
    expect(stored).toHaveLength(1);
    expect(stored[0]?.Id).toBe(keepId);
  });
});
