import {
  DatasourceError,
  IsolationLevel,
  StatementTextRenderer,
  type DatasourceOptions,
  type ICommand,
  type IConnection,
  type IsolationLevelName,
  type ITransaction,
} from "@deterministic-code/datasources";
import { createRequire } from "node:module";
import { MysqlCommand } from "./command.ts";
import type { MysqlConnectionOptions } from "./connection-options.ts";
import {
  mysql2Pool,
  type IMysqlClient,
  type IMysqlPool,
  type Mysql2Module,
  type MysqlCreateConnection,
  type MysqlCreatePool,
} from "./i-mysql-engine.ts";
import { IsolationSql } from "./IsolationSql.ts";
import { MysqlStatementRenderer } from "./MysqlStatementRenderer.ts";
import { MysqlTransaction } from "./transaction.ts";

const require = createRequire(import.meta.url);
const ANSI_QUOTES = "SET SESSION sql_mode = CONCAT(@@sql_mode, ',ANSI_QUOTES')";

const setup = async (client: IMysqlClient): Promise<void> => {
  await client.query(ANSI_QUOTES);
  await client.query("SET time_zone = '+00:00'");
};

export const isClosedOrIo = (error: unknown): boolean => {
  const codes = new Set(["PROTOCOL_CONNECTION_LOST", "ECONNRESET", "EPIPE", "ECONNREFUSED"]);
  for (let current = error; current; current = (current as { cause?: unknown }).cause) {
    const item = current as { code?: string; fatal?: boolean; errno?: number };
    if (item.fatal === true) return true;
    if (item.code && codes.has(item.code)) return true;
    if ([1927, 2006, 2013, 4031].includes(item.errno ?? 0)) return true;
    if (!(current as { cause?: unknown }).cause) break;
  }
  return false;
};

export class MysqlConnection implements IConnection {
  readonly provider = "mysql";
  url: string;
  isOpen = false;
  private client?: IMysqlClient;
  private pool?: IMysqlPool;
  private pinned?: IMysqlClient;
  private readonly connect?: MysqlCreateConnection;
  private readonly createPool?: MysqlCreatePool;

  static from = (options?: DatasourceOptions): MysqlConnection => {
    const url = options?.DATASOURCE_URL ?? "";
    return new MysqlConnection({
      url,
      pool: mysql2Pool(require("mysql2/promise") as Mysql2Module),
    });
  };

  constructor(options: MysqlConnectionOptions = {}) {
    this.url = options.url ?? "";
    this.connect = options.connect;
    this.createPool = options.pool;
  }

  createCommand = (): ICommand =>
    new MysqlCommand(this, new StatementTextRenderer(t => new MysqlStatementRenderer(t)));

  async open(): Promise<void> {
    if (this.isOpen) throw new DatasourceError("Connection is already open");
    if (this.createPool) {
      this.pool = this.createPool(this.url);
      const probe = await this.pool.getConnection();
      await setup(probe);
      await this.releaseClient(probe);
    } else {
      if (!this.connect) throw new DatasourceError("MySQL engine is required");
      this.client = await this.connect(this.url);
      await setup(this.client);
    }
    this.isOpen = true;
  }

  async close(): Promise<void> {
    if (this.pinned) {
      const pinned = this.pinned;
      this.pinned = undefined;
      await this.releaseClient(pinned);
      if (!pinned.release) await pinned.end();
    }
    await this.pool?.end();
    this.pool = undefined;
    await this.client?.end();
    this.client = undefined;
    this.isOpen = false;
  }

  [Symbol.asyncDispose] = (): Promise<void> => this.close();

  async startTransaction(
    isolation: IsolationLevelName = IsolationLevel.ReadCommitted,
  ): Promise<ITransaction> {
    this.ensureOpen();
    const client = await this.checkout();
    this.pinned = client;
    try {
      await client.query(`SET TRANSACTION ISOLATION LEVEL ${IsolationSql.of(isolation)}`);
      await client.beginTransaction();
    } catch (error) {
      this.pinned = undefined;
      await this.releaseClient(client);
      throw error;
    }
    return new MysqlTransaction(this, isolation);
  }

  ensureOpen(): void {
    if (!this.isOpen) throw new DatasourceError("Connection is not open");
  }

  require(): IMysqlClient {
    if (!this.isOpen) throw new DatasourceError("Connection is not open");
    const client = this.pinned ?? this.client;
    if (!client) throw new DatasourceError("Connection is not open");
    return client;
  }

  canRetry(error: unknown): boolean {
    return this.pinned === undefined && isClosedOrIo(error);
  }

  async withSession<T>(work: (client: IMysqlClient) => Promise<T>): Promise<T> {
    this.ensureOpen();
    const client = await this.checkout();
    try {
      return await work(client);
    } catch (error) {
      if (!this.canRetry(error)) throw error;
    } finally {
      await this.releaseClient(client);
    }
    const retry = await this.checkout();
    try {
      return await work(retry);
    } finally {
      await this.releaseClient(retry);
    }
  }

  async finish(sql: "COMMIT" | "ROLLBACK"): Promise<void> {
    this.ensureOpen();
    const client = this.pinned ?? this.client;
    if (!client) throw new DatasourceError("Connection is not open");
    try {
      if (sql === "COMMIT") await client.commit();
      else await client.rollback();
    } finally {
      if (this.pinned) {
        this.pinned = undefined;
        await this.releaseClient(client);
      }
    }
  }

  private async checkout(): Promise<IMysqlClient> {
    this.ensureOpen();
    if (this.pinned) return this.pinned;
    if (this.client) return this.client;
    const client = await this.pool!.getConnection();
    await setup(client);
    return client;
  }

  private async releaseClient(client: IMysqlClient): Promise<void> {
    if (client === this.pinned) return;
    await client.release?.();
  }
}
