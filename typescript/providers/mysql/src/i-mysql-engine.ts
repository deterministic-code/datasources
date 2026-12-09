import type { Parameter } from "@deterministic-code/datasources";
import type { Cells, Scalar } from "./scalar.ts";

export interface MysqlExecuteResult {
  rowsAffected: number;
  result?: Scalar;
  parameters?: Parameter[];
}

export interface MysqlQueryHeader {
  affectedRows?: number;
  insertId?: Scalar;
}

export interface IMysqlClient {
  query(
    sql: string,
    params?: Record<string, Scalar>,
  ): Promise<[MysqlQueryHeader | Cells[]]>;
  queryRows(sql: string, params?: Record<string, Scalar>): AsyncIterable<Cells>;
  beginTransaction(): Promise<void>;
  commit(): Promise<void>;
  rollback(): Promise<void>;
  end(): Promise<void>;
  release?: () => void | Promise<void>;
}

export interface IMysqlPool {
  getConnection(): Promise<IMysqlClient>;
  end(): Promise<void>;
}

interface MysqlCoreQuery {
  stream(): AsyncIterable<Cells>;
}

interface Mysql2PromiseConnection extends IMysqlClient {
  connection: {
    query(sql: string, params?: Record<string, Scalar>): MysqlCoreQuery;
  };
  release?: () => void;
}

export type MysqlCreateConnection = (url: string) => Promise<IMysqlClient>;
export type MysqlCreatePool = (url: string) => IMysqlPool;

const connectOptions = (uri: string) => ({
  uri,
  namedPlaceholders: true,
  timezone: "Z" as const,
  decimalNumbers: true,
});

export type Mysql2Module = {
  createConnection: (
    options: { uri: string; namedPlaceholders: boolean; timezone: string; decimalNumbers: boolean },
  ) => Promise<IMysqlClient>;
  createPool?: (
    options: { uri: string; namedPlaceholders: boolean; timezone: string; decimalNumbers: boolean },
  ) => {
    getConnection(): Promise<Mysql2PromiseConnection>;
    end(): Promise<void>;
  };
};

const wrap = (client: Mysql2PromiseConnection, pooled: boolean): IMysqlClient => ({
  query: (sql, params) => client.query(sql, params),
  queryRows: (sql, params) => client.connection.query(sql, params).stream(),
  beginTransaction: () => client.beginTransaction(),
  commit: () => client.commit(),
  rollback: () => client.rollback(),
  end: () => pooled ? Promise.resolve(client.release?.()) : client.end(),
  release: pooled ? () => client.release?.() : undefined,
});

export const mysql2Connect = (mysql: Mysql2Module): MysqlCreateConnection => async (uri: string) => {
  const client = (await mysql.createConnection(connectOptions(uri))) as Mysql2PromiseConnection;
  return wrap(client, false);
};

export const mysql2Pool = (mysql: Mysql2Module): MysqlCreatePool => (uri: string) => {
  if (!mysql.createPool) throw new Error("mysql2 createPool is required");
  const pool = mysql.createPool(connectOptions(uri));
  return {
    getConnection: async () => wrap(await pool.getConnection(), true),
    end: () => pool.end(),
  };
};
