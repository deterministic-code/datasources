import { Datasource, Native } from "@deterministic-code/datasources";
import { SqliteDriver } from "@deterministic-code/datasources-sqlite";
import { describe, expect, it } from "vitest";
import { UserBasesRepository } from "../generated/repositories/userBasesRepository.ts";
import { UsersService } from "../generated/services/usersService.ts";
import { userBaseCreate } from "../generated/types/view/userBaseCreate.ts";

describe("UsersService", () => {
  it("round trips a user", async () => {
    const ds = new Datasource("sqlite", new SqliteDriver(), { DATASOURCE_URL: "sqlite:///:memory:" });
    const connection = await ds.createConnection();
    await connection.open();
    await connection.createCommand().executeNative(
      new Native(`
      CREATE TABLE users (
        id INTEGER PRIMARY KEY,
        uuid TEXT NOT NULL DEFAULT '00000000-0000-0000-0000-000000000000',
        username TEXT NOT NULL,
        password TEXT NOT NULL,
        is_enabled INTEGER NOT NULL DEFAULT 1,
        created TEXT NOT NULL DEFAULT '2020-01-01T00:00:00.000Z',
        updated BLOB NOT NULL DEFAULT X'00'
      )
    `),
    );
    const repo = new UserBasesRepository(connection);
    const service = new UsersService(repo);
    const created = await service.create(userBaseCreate({ username: "ada", password: "secret" }));

    const found = await service.getByUsername("ada");
    expect(found).toHaveLength(1);
    expect(found[0]?.id).toBe(created.id);
    expect(await service.getUsernameById(created.id)).toEqual(["ada"]);
    expect((await service.getSingleByUuid(found[0]!.uuid))?.id).toBe(created.id);
    expect((await service.getByIsEnabled(true)).some((row) => row.id === created.id)).toBe(true);
    expect((await service.getByGreaterThanId(0)).some((row) => row.id === created.id)).toBe(true);

    created.username = "ada-v2";
    const updated = await service.updateBy(created);
    expect(updated.rowsAffected).toBe(1);
    expect((await service.getByUsername("ada-v2"))[0]?.id).toBe(created.id);

    const deleted = await service.deleteByUsername("ada-v2");
    expect(deleted.rowsAffected).toBe(1);
    expect(await service.getByUsername("ada-v2")).toEqual([]);
  });
});
