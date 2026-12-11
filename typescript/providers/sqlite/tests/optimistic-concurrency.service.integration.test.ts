import { describe, expect, it } from "vitest";
import {
  ChangeCasingMapper,
  CRUDRepository,
  createCRUDRepositoryOptions,
  Datasource,
  DatasourceError,
  DictionaryMapper,
  eq,
  Where,
  type ICRUDRepository,
  type IConnection,
  type Response,
} from "@deterministic-code/datasources";
import { Native } from "@deterministic-code/datasources";
import { SqliteDriver } from "../src/SqliteDriver.ts";

class Account {
  Id = 0;
  Version = 0;
  Name = "";
}

class Stamp {
  Id = 0;
  Version: Uint8Array = new Uint8Array();
  Name = "";
}

class AccountsService {
  constructor(private readonly repository: ICRUDRepository<Account>) {}

  async update_by(item: Account): Promise<Response> {
    const expected = item.Version;
    item.Version = Number(expected) + 1;
    const response = await this.repository.update(
      item,
      new Where("Id", eq, item.Id).and("Version", eq, expected),
      { requireOneRow: true },
    );
    if (response.rowsAffected !== 1) throw new DatasourceError(`Update affected ${response.rowsAffected} rows`);
    return response;
  }

  async delete_by(item: Account): Promise<Response> {
    const response = await this.repository.delete(
      item,
      new Where("Id", eq, item.Id).and("Version", eq, item.Version),
      { requireOneRow: true },
    );
    if (response.rowsAffected !== 1) throw new DatasourceError(`Delete affected ${response.rowsAffected} rows`);
    return response;
  }
}

class StampsService {
  constructor(private readonly repository: ICRUDRepository<Stamp>) {}

  async update_by(item: Stamp): Promise<Response> {
    const expected = item.Version;
    const response = await this.repository.update(
      item,
      new Where("Id", eq, item.Id).and("Version", eq, expected),
      { requireOneRow: true },
    );
    if (response.rowsAffected !== 1) throw new DatasourceError(`Update affected ${response.rowsAffected} rows`);
    return response;
  }
}

const bytes = (value: Uint8Array | undefined): number[] => [...(value ?? new Uint8Array())];

const open = async (): Promise<{
  connection: IConnection;
  repo: CRUDRepository<Account>;
  service: AccountsService;
}> => {
  const ds = new Datasource("sqlite", new SqliteDriver(), { DATASOURCE_URL: "sqlite:///:memory:" });
  const connection = await ds.createConnection();
  await connection.open();
  await connection.createCommand().executeNative(
    new Native(`
      CREATE TABLE account (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        version INTEGER NOT NULL,
        name TEXT NOT NULL
      )
    `),
  );
  const casing = new ChangeCasingMapper("pascalCase", "snakeCase");
  const repo = new CRUDRepository(connection, {
    ...createCRUDRepositoryOptions(Account),
    entity: "Account",
    entityMapper: new DictionaryMapper([["Account", "account"]]),
    propertyMappings: casing,
    ids: ["Id"],
  });
  return { connection, repo, service: new AccountsService(repo) };
};

describe("optimistic concurrency service", () => {
  it("successful update increments version", async () => {
    const { repo, service } = await open();
    const created = await repo.create(Object.assign(new Account(), { Name: "alice", Version: 1 }));
    created.Name = "alice-v2";
    const updated = await service.update_by(created);
    const loaded = await repo.readSingleById(created.Id);
    expect(updated.rowsAffected).toBe(1);
    expect(loaded?.Version).toBe(2);
    expect(loaded?.Name).toBe("alice-v2");
  });

  it("stale update throws and row is unchanged", async () => {
    const { repo, service } = await open();
    const created = await repo.create(Object.assign(new Account(), { Name: "alice", Version: 1 }));
    created.Name = "alice-v2";
    await service.update_by(created);
    created.Name = "alice-stale";
    created.Version = 1;
    await expect(service.update_by(created)).rejects.toThrow(/Update affected 0 rows/);
    const loaded = await repo.readSingleById(created.Id);
    expect(loaded?.Version).toBe(2);
    expect(loaded?.Name).toBe("alice-v2");
  });

  it("retry with current version succeeds", async () => {
    const { repo, service } = await open();
    const created = await repo.create(Object.assign(new Account(), { Name: "alice", Version: 1 }));
    created.Name = "alice-v2";
    await service.update_by(created);
    const current = await repo.readSingleById(created.Id);
    current!.Name = "alice-v3";
    const updated = await service.update_by(current!);
    const loaded = await repo.readSingleById(created.Id);
    expect(updated.rowsAffected).toBe(1);
    expect(loaded?.Version).toBe(3);
    expect(loaded?.Name).toBe("alice-v3");
  });

  it("stale delete throws then current delete succeeds", async () => {
    const { repo, service } = await open();
    const created = await repo.create(Object.assign(new Account(), { Name: "bob", Version: 1 }));
    created.Name = "bob-v2";
    await service.update_by(created);
    created.Version = 1;
    await expect(service.delete_by(created)).rejects.toThrow(/Delete affected 0 rows/);
    const kept = await repo.readSingleById(created.Id);
    expect(kept?.Version).toBe(2);
    const current = await repo.readSingleById(created.Id);
    const removed = await service.delete_by(current!);
    expect(removed.rowsAffected).toBe(1);
    expect(await repo.readSingleById(created.Id)).toBeUndefined();
  });

  it("second connection with old version throws", async () => {
    const uri = `sqlite:///file:occ-${crypto.randomUUID()}?mode=memory&cache=shared`;
    const writerDs = new Datasource("sqlite", new SqliteDriver(), { DATASOURCE_URL: uri });
    const readerDs = new Datasource("sqlite", new SqliteDriver(), { DATASOURCE_URL: uri });
    const writer = await writerDs.createConnection();
    await writer.open();
    await writer.createCommand().executeNative(
      new Native(`
        CREATE TABLE account (
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          version INTEGER NOT NULL,
          name TEXT NOT NULL
        )
      `),
    );
    const reader = await readerDs.createConnection();
    await reader.open();
    const casing = new ChangeCasingMapper("pascalCase", "snakeCase");
    const options = {
      ...createCRUDRepositoryOptions(Account),
      entity: "Account",
      entityMapper: new DictionaryMapper([["Account", "account"]]),
      propertyMappings: casing,
      ids: ["Id"] as const,
    };
    const writerRepo = new CRUDRepository(writer, options);
    const readerRepo = new CRUDRepository(reader, options);
    const writerService = new AccountsService(writerRepo);
    const readerService = new AccountsService(readerRepo);
    const created = await writerRepo.create(Object.assign(new Account(), { Name: "carol", Version: 1 }));
    const stale = await readerRepo.readSingleById(created.Id);
    created.Name = "carol-writer";
    await writerService.update_by(created);
    stale!.Name = "carol-reader";
    await expect(readerService.update_by(stale!)).rejects.toThrow(/Update affected 0 rows/);
    const loaded = await writerRepo.readSingleById(created.Id);
    expect(loaded?.Name).toBe("carol-writer");
    expect(loaded?.Version).toBe(2);
  });

  it("missing id throws", async () => {
    const { service } = await open();
    await expect(service.update_by(Object.assign(new Account(), { Id: 999, Name: "missing", Version: 1 }))).rejects.toThrow(
      /Update affected 0 rows/,
    );
    await expect(service.delete_by(Object.assign(new Account(), { Id: 999, Version: 1 }))).rejects.toThrow(
      /Delete affected 0 rows/,
    );
  });

  it("binary stamp does not increment and stale throws", async () => {
    const ds = new Datasource("sqlite", new SqliteDriver(), { DATASOURCE_URL: "sqlite:///:memory:" });
    const connection = await ds.createConnection();
    await connection.open();
    await connection.createCommand().executeNative(
      new Native(`
        CREATE TABLE stamp (
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          version BLOB NOT NULL,
          name TEXT NOT NULL
        )
      `),
    );
    const casing = new ChangeCasingMapper("pascalCase", "snakeCase");
    const repo = new CRUDRepository(connection, {
      ...createCRUDRepositoryOptions(Stamp),
      entity: "Stamp",
      entityMapper: new DictionaryMapper([["Stamp", "stamp"]]),
      propertyMappings: casing,
      ids: ["Id"],
    });
    const service = new StampsService(repo);
    const first = new Uint8Array([1]);
    const created = await repo.create(Object.assign(new Stamp(), { Name: "seal", Version: first }));
    created.Name = "seal-v2";
    const updated = await service.update_by(created);
    const loaded = await repo.readSingleById(created.Id);
    expect(updated.rowsAffected).toBe(1);
    expect(bytes(loaded?.Version)).toEqual([1]);
    expect(loaded?.Name).toBe("seal-v2");
    created.Version = new Uint8Array([9]);
    await expect(service.update_by(created)).rejects.toThrow(/Update affected 0 rows/);
    expect((await repo.readSingleById(created.Id))?.Name).toBe("seal-v2");
  });

  it("repository update without where still writes", async () => {
    const { repo } = await open();
    const created = await repo.create(Object.assign(new Account(), { Name: "ada", Version: 1 }));
    created.Name = "ada-direct";
    created.Version = 9;
    const updated = await repo.update(created);
    const loaded = await repo.readSingleById(created.Id);
    expect(updated.rowsAffected).toBe(1);
    expect(loaded?.Version).toBe(9);
    expect(loaded?.Name).toBe("ada-direct");
  });

  it("two-argument update on ICRUDRepository still writes", async () => {
    const { repo } = await open();
    const crud: ICRUDRepository<Account> = repo;
    const created = await crud.create(Object.assign(new Account(), { Name: "ada", Version: 1 }));
    created.Name = "ada-v2";
    const updated = await crud.update(created);
    const loaded = await crud.readSingleById(created.Id);
    expect(updated.rowsAffected).toBe(1);
    expect(loaded?.Name).toBe("ada-v2");
  });
});
