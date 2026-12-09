import { beforeAll, describe, expect, it } from "vitest";
import { Native } from "@deterministic-code/datasources";
import { ensureCompose } from "../../ensure-compose.ts";
import { MysqlCommand } from "../src/command.ts";
import { MysqlConnection } from "../src/connection.ts";
import type { Mysql2Module } from "../src/i-mysql-engine.ts";

let url = (process.env.MYSQL_URL ??= "mysql://ds:ds@127.0.0.1:3306/datasources");

beforeAll(() => {
  ensureCompose("mysql");
  url = process.env.MYSQL_URL ?? url;
}, 120_000);

const replaceDatabase = (base: string, name: string): string => {
  const parsed = new URL(base);
  parsed.pathname = `/${name}`;
  return parsed.toString();
};

const isolate = async (base: string) => {
  const mysql = (await import("mysql2/promise")) as Mysql2Module;
  const name = `ds_${crypto.randomUUID().replaceAll("-", "").slice(0, 16)}`;
  const admin = await mysql.createConnection({
    uri: base,
    namedPlaceholders: true,
  });
  await admin.query(`CREATE DATABASE \`${name}\``);
  await admin.end();
  return {
    url: replaceDatabase(base, name),
    cleanup: async () => {
      const drop = await mysql.createConnection({
        uri: base,
        namedPlaceholders: true,
      });
      await drop.query(`DROP DATABASE \`${name}\``);
      await drop.end();
    },
  };
};

const sessionId = async (command: MysqlCommand): Promise<number> => {
  await using reader = await command.executeReaderNative(new Native("SELECT CONNECTION_ID() AS id"));
  expect(await reader.next()).toBe(true);
  return Number((reader.current as { id: number }).id);
};

const kill = async (base: string, id: number) => {
  const mysql = (await import("mysql2/promise")) as Mysql2Module;
  const killer = await mysql.createConnection({ uri: base, namedPlaceholders: true });
  await killer.query(`KILL CONNECTION ${id}`);
  await killer.end();
};

const count = async (command: MysqlCommand): Promise<number> => {
  await using reader = await command.executeReaderNative(new Native("SELECT COUNT(*) AS n FROM t"));
  expect(await reader.next()).toBe(true);
  return Number((reader.current as { n: number }).n);
};

describe("mysql reconnect and pool", () => {
  it("reconnects after kill", async () => {
    const isolated = await isolate(url);
    try {
      const connection = MysqlConnection.from({ DATASOURCE_URL: isolated.url });
      await connection.open();
      const command = new MysqlCommand(connection);
      const id = await sessionId(command);
      await kill(isolated.url, id);
      await using reader = await command.executeReaderNative(new Native("SELECT 1 AS n"));
      expect(await reader.next()).toBe(true);
      expect((reader.current as { n: number }).n).toBe(1);
      await connection.close();
    } finally {
      await isolated.cleanup();
    }
  });

  it("does not retry inside a transaction", async () => {
    const isolated = await isolate(url);
    try {
      const connection = MysqlConnection.from({ DATASOURCE_URL: isolated.url });
      await connection.open();
      const command = new MysqlCommand(connection);
      await connection.startTransaction();
      const id = await sessionId(command);
      await kill(isolated.url, id);
      await expect(command.executeNative(new Native("SELECT 1"))).rejects.toThrow();
      await connection.close();
    } finally {
      await isolated.cleanup();
    }
  });

  it("pooled reads overlap", async () => {
    const isolated = await isolate(url);
    try {
      const connection = MysqlConnection.from({ DATASOURCE_URL: isolated.url });
      await connection.open();
      const started = Date.now();
      await Promise.all([
        new MysqlCommand(connection).executeNative(new Native("SELECT SLEEP(1)")),
        new MysqlCommand(connection).executeNative(new Native("SELECT SLEEP(1)")),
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
      const writer = MysqlConnection.from({ DATASOURCE_URL: isolated.url });
      const reader = MysqlConnection.from({ DATASOURCE_URL: isolated.url });
      await writer.open();
      await reader.open();
      const write = new MysqlCommand(writer);
      const read = new MysqlCommand(reader);
      await write.executeNative(new Native("CREATE TABLE t (id INTEGER PRIMARY KEY AUTO_INCREMENT, name TEXT)"));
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
