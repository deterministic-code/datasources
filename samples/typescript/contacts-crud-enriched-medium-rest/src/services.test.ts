import { Datasource, Native } from "@deterministic-code/datasources";
import { SqliteDriver } from "@deterministic-code/datasources-sqlite";
import { describe, expect, it } from "vitest";
import { LegacyContactsRepository } from "../generated/repositories/legacyContactsRepository.ts";
import { LegacyContactsService } from "../generated/services/legacyContactsService.ts";
import { legacyContact } from "../generated/types/view/legacyContact.ts";

describe("LegacyContactsService", () => {
  it("round trips a legacy contact", async () => {
    const ds = new Datasource("sqlite", new SqliteDriver(), { DATASOURCE_URL: "sqlite:///:memory:" });
    const connection = await ds.createConnection();
    await connection.open();
    await connection.createCommand().executeNative(
      new Native(`
      CREATE TABLE OldContactsTbl (
        CntID TEXT PRIMARY KEY,
        FirstNm TEXT NOT NULL,
        LastNm TEXT NOT NULL,
        EmailAddr TEXT,
        ImpDate TEXT
      )
    `),
    );
    const repo = new LegacyContactsRepository(connection);
    const service = new LegacyContactsService(repo);
    const created = await repo.create(
      legacyContact({ key: "ada", firstName: "Ada", lastName: "Lovelace", email: "ada@example.com" }),
    );

    const found = await service.getByEmail("ada@example.com");
    expect(found).toHaveLength(1);
    expect(found[0]?.key).toBe(created.key);
    expect((await service.getByFirstNameAndLastName("Ada", "Lovelace"))[0]?.key).toBe(created.key);

    const updated = await service.updateSetFirstNameByEmail("Augusta", "ada@example.com");
    expect(updated.rowsAffected).toBe(1);
    expect((await service.getByEmail("ada@example.com"))[0]?.firstName).toBe("Augusta");

    const deleted = await service.deleteByEmail("ada@example.com");
    expect(deleted.rowsAffected).toBe(1);
    expect(await service.getByEmail("ada@example.com")).toEqual([]);
  });
});
