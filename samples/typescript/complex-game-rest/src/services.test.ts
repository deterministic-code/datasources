import { Datasource, Native } from "@deterministic-code/datasources";
import { SqliteDriver } from "@deterministic-code/datasources-sqlite";
import { describe, expect, it } from "vitest";
import { RolesRepository } from "../generated/repositories/rolesRepository.ts";
import { RolesService } from "../generated/services/rolesService.ts";
import { roleCreate } from "../generated/types/view/roleCreate.ts";

describe("RolesService", () => {
  it("round trips a role", async () => {
    const ds = new Datasource("sqlite", new SqliteDriver(), { DATASOURCE_URL: "sqlite:///:memory:" });
    const connection = await ds.createConnection();
    await connection.open();
    await connection.createCommand().executeNative(
      new Native(`
      CREATE TABLE roles (
        id INTEGER PRIMARY KEY,
        uuid TEXT,
        created TEXT,
        updated TEXT NOT NULL DEFAULT '2020-01-01T00:00:00.000Z',
        version BLOB NOT NULL DEFAULT x'00',
        name TEXT NOT NULL,
        description TEXT,
        is_enabled INTEGER NOT NULL DEFAULT 1
      )
    `),
    );
    const repo = new RolesRepository(connection);
    const service = new RolesService(repo);
    const created = await service.create(roleCreate({ name: "admin", description: "all" }));

    const found = await service.getByName("admin");
    expect(found).toHaveLength(1);
    expect(found[0]?.id).toBe(created.id);
    expect(await service.getNameById(created.id)).toEqual(["admin"]);
    expect((await service.getSingleByUuid(found[0]!.uuid))?.id).toBe(created.id);
    expect((await service.getByIsEnabled(true)).some((row) => row.id === created.id)).toBe(true);
    expect((await service.getByGreaterThanId(0)).some((row) => row.id === created.id)).toBe(true);

    const stale = created.version;
    created.name = "owner";
    const updated = await service.updateBy(created);
    expect(updated.rowsAffected).toBe(1);
    expect((await service.getByName("owner"))[0]?.id).toBe(created.id);

    created.version = Buffer.from([1]).toString("base64");
    await repo.update(created);
    created.version = stale;
    created.name = "stale";
    await expect(service.updateBy(created)).rejects.toThrow(/Update affected 0 rows/);

    const current = (await service.getByName("owner"))[0]!;
    current.name = "lead";
    const retry = await service.updateBy(current);
    expect(retry.rowsAffected).toBe(1);
    expect((await service.getByName("lead"))[0]?.id).toBe(created.id);

    const deleted = await service.deleteByName("lead");
    expect(deleted.rowsAffected).toBe(1);
    expect(await service.getByName("lead")).toEqual([]);
  });
});
