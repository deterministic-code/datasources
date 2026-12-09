import { beforeAll, describe, expect, it } from "vitest";
import { Native } from "@deterministic-code/datasources";
import { ensureCompose } from "../../ensure-compose.ts";
import { PostgresCommand } from "../src/command.ts";
import { PostgresConnection } from "../src/connection.ts";
import type { PgModule } from "../src/i-postgres-driver.ts";

let url = (process.env.POSTGRES_URL ??= "postgres://ds:ds@127.0.0.1:5432/datasources");

beforeAll(() => {
  ensureCompose("postgres");
  url = process.env.POSTGRES_URL ?? url;
}, 120_000);

const isolate = async (base: string) => {
  const pg = (await import("pg")) as PgModule;
  const Client = pg.default?.Client ?? pg.Client;
  const schema = `ds_${crypto.randomUUID().replaceAll("-", "").slice(0, 16)}`;
  const admin = new Client({ connectionString: base });
  await admin.connect();
  await admin.query(`CREATE SCHEMA ${schema}`);
  await admin.end();
  return {
    schema,
    url: `${base}${base.includes("?") ? "&" : "?"}schema=${schema}`,
    cleanup: async () => {
      const drop = new Client({ connectionString: base });
      await drop.connect();
      await drop.query(`DROP SCHEMA ${schema} CASCADE`);
      await drop.end();
    },
  };
};

const backendPid = async (command: PostgresCommand): Promise<number> => {
  await using reader = await command.executeReaderNative(new Native("SELECT pg_backend_pid() AS id"));
  expect(await reader.next()).toBe(true);
  return Number((reader.current as { id: number }).id);
};

const terminate = async (base: string, pid: number) => {
  const pg = (await import("pg")) as PgModule;
  const Client = pg.default?.Client ?? pg.Client;
  const killer = new Client({ connectionString: base });
  await killer.connect();
  await killer.query(`SELECT pg_terminate_backend(${pid})`);
  await killer.end();
};

const count = async (command: PostgresCommand): Promise<number> => {
  await using reader = await command.executeReaderNative(new Native("SELECT COUNT(*) AS n FROM t"));
  expect(await reader.next()).toBe(true);
  return Number((reader.current as { n: number }).n);
};

describe("postgres reconnect and pool", () => {
  it("reconnects after terminate", async () => {
    const isolated = await isolate(url);
    try {
      const connection = PostgresConnection.from({ DATASOURCE_URL: isolated.url });
      await connection.open();
      const command = new PostgresCommand(connection);
      const pid = await backendPid(command);
      await terminate(url, pid);
      await using reader = await command.executeReaderNative(new Native("SELECT 1 AS n"));
      expect(await reader.next()).toBe(true);
      expect(Number((reader.current as { n: number }).n)).toBe(1);
      await connection.close();
    } finally {
      await isolated.cleanup();
    }
  });

  it("does not retry inside a transaction", async () => {
    const isolated = await isolate(url);
    try {
      const connection = PostgresConnection.from({ DATASOURCE_URL: isolated.url });
      await connection.open();
      const command = new PostgresCommand(connection);
      await connection.startTransaction();
      const pid = await backendPid(command);
      await terminate(url, pid);
      await expect(command.executeNative(new Native("SELECT 1"))).rejects.toThrow();
      await connection.close();
    } finally {
      await isolated.cleanup();
    }
  });

  it("pooled reads overlap", async () => {
    const isolated = await isolate(url);
    try {
      const connection = PostgresConnection.from({ DATASOURCE_URL: isolated.url });
      await connection.open();
      const started = Date.now();
      await Promise.all([
        new PostgresCommand(connection).executeNative(new Native("SELECT pg_sleep(1)")),
        new PostgresCommand(connection).executeNative(new Native("SELECT pg_sleep(1)")),
      ]);
      expect(Date.now() - started).toBeLessThan(1500);
      await connection.close();
    } finally {
      await isolated.cleanup();
    }
  });

  it("hides an uncommitted insert from another connection", async () => {
    const isolated = await isolate(url);
    try {
      const writer = PostgresConnection.from({ DATASOURCE_URL: isolated.url });
      const reader = PostgresConnection.from({ DATASOURCE_URL: isolated.url });
      await writer.open();
      await reader.open();
      const write = new PostgresCommand(writer);
      const read = new PostgresCommand(reader);
      await write.executeNative(new Native("CREATE TABLE t (id SERIAL PRIMARY KEY, name TEXT)"));
      const txn = await writer.startTransaction();
      await write.executeNative(new Native("INSERT INTO t (name) VALUES ('hidden')"));
      expect(await count(write)).toBe(1);
      expect(await count(read)).toBe(0);
      await txn.commit();
      expect(await count(read)).toBe(1);
      await writer.close();
      await reader.close();
    } finally {
      await isolated.cleanup();
    }
  });
});
