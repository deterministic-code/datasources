import { Datasource, Native } from "@deterministic-code/datasources";
import { SqliteDriver } from "@deterministic-code/datasources-sqlite";
import { describe, expect, it } from "vitest";
import { NodesRepository } from "../generated/repositories/nodesRepository.ts";
import { NodesService } from "../generated/services/nodesService.ts";
import { nodeCreate } from "../generated/types/view/nodeCreate.ts";

describe("NodesService", () => {
  it("round trips a node", async () => {
    const ds = new Datasource("sqlite", new SqliteDriver(), { DATASOURCE_URL: "sqlite:///:memory:" });
    const connection = await ds.createConnection();
    await connection.open();
    await connection.createCommand().executeNative(
      new Native(`
      CREATE TABLE nodes (
        id INTEGER PRIMARY KEY,
        value TEXT NOT NULL
      )
    `),
    );
    const repo = new NodesRepository(connection);
    const service = new NodesService(repo);
    const created = await service.create(nodeCreate({ value: "core" }));

    const found = await service.getByValue("core");
    expect(found).toHaveLength(1);
    expect(found[0]?.id).toBe(created.id);
    expect(await service.getValueById(created.id)).toEqual(["core"]);
    expect((await service.getByGreaterThanId(0)).some((row) => row.id === created.id)).toBe(true);

    created.value = "hub";
    const updated = await service.updateBy(created);
    expect(updated.rowsAffected).toBe(1);
    expect((await service.getByValue("hub"))[0]?.id).toBe(created.id);

    const deleted = await service.deleteByValue("hub");
    expect(deleted.rowsAffected).toBe(1);
    expect(await service.getByValue("hub")).toEqual([]);
  });
});
