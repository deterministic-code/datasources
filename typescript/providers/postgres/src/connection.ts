import {
  DatasourceError,
  DatasourceUrlParser,
  IsolationLevel,
  StatementTextRenderer,
  type DatasourceOptions,
  type ICommand,
  type IConnection,
  type IsolationLevelName,
  type ITransaction,
} from "@deterministic-code/datasources";
import { createRequire } from "node:module";
import { PostgresCommand } from "./command.ts";
import type { PostgresConnectionOptions } from "./connection-options.ts";
import {
  pgPool,
  type IPgClient,
  type IPgPool,
  type PgClientCtor,
  type PgCreatePool,
  type PgModule,
} from "./i-postgres-driver.ts";
import { PostgresStatementRenderer } from "./PostgresStatementRenderer.ts";
import { PostgresTransaction } from "./transaction.ts";

const require = createRequire(import.meta.url);

const isoSql = (isolation: IsolationLevelName): string =>
  isolation === IsolationLevel.ReadUncommitted
    ? "READ UNCOMMITTED"
    : isolation === IsolationLevel.ReadCommitted
      ? "READ COMMITTED"
      : isolation === IsolationLevel.RepeatableRead
        ? "REPEATABLE READ"
        : "SERIALIZABLE";

export const isClosedOrIo = (error: unknown): boolean => {
  const codes = new Set(["57P01", "57P02", "57P03", "08006", "08003", "08001", "ECONNRESET", "EPIPE"]);
  for (let current = error; current; current = (current as { cause?: unknown }).cause) {
    const item = current as { code?: string; message?: string };
    if (item.code && codes.has(item.code)) return true;
    if (typeof item.message === "string" && /terminat|connection.*end|not queryable/i.test(item.message))
      return true;
    if (!(current as { cause?: unknown }).cause) break;
  }
  return false;
};

export class PostgresConnection implements IConnection {
  readonly provider = "postgres";
  url: string;
  schema?: string;
  isOpen = false;
  private client?: IPgClient;
  private pool?: IPgPool;
  private pinned?: IPgClient;
  private readonly Client?: PgClientCtor;
  private readonly createPool?: PgCreatePool;

  static from = (options?: DatasourceOptions): PostgresConnection => {
    const url = options?.DATASOURCE_URL ?? "";
    return new PostgresConnection({
      url,
      schema: DatasourceUrlParser.parse(url)?.schema,
      pool: pgPool(require("pg") as PgModule),
    });
  };

  constructor(options: PostgresConnectionOptions = {}) {
    this.url = options.url ?? "";
    this.schema = options.schema;
    this.Client = options.Client;
    this.createPool = options.pool;
  }

  createCommand = (): ICommand =>
    new PostgresCommand(this, new StatementTextRenderer(t => new PostgresStatementRenderer(t)));

  async open(): Promise<void> {
    if (this.isOpen) throw new DatasourceError("Connection is already open");
    if (this.createPool) {
      this.pool = this.createPool(this.url);
      const probe = await this.pool.connect();
      await this.setup(probe);
      await this.releaseClient(probe);
    } else {
      if (!this.Client) throw new DatasourceError("Postgres driver is required");
      this.client = new this.Client({ connectionString: this.url });
      await this.client.connect();
      await this.setup(this.client);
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
      await client.query(`BEGIN ISOLATION LEVEL ${isoSql(isolation)}`);
    } catch (error) {
      this.pinned = undefined;
      await this.releaseClient(client);
      throw error;
    }
    return new PostgresTransaction(this, isolation);
  }

  ensureOpen(): void {
    if (!this.isOpen) throw new DatasourceError("Connection is not open");
  }

  require(): IPgClient {
    if (!this.isOpen) throw new DatasourceError("Connection is not open");
    const client = this.pinned ?? this.client;
    if (!client) throw new DatasourceError("Connection is not open");
    return client;
  }

  canRetry(error: unknown): boolean {
    return this.pinned === undefined && isClosedOrIo(error);
  }

  async withSession<T>(work: (client: IPgClient) => Promise<T>): Promise<T> {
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

  async exec(sql: string): Promise<void> {
    await this.withSession(async (client) => {
      await client.query(sql);
    });
  }

  async finish(sql: string): Promise<void> {
    this.ensureOpen();
    const client = this.pinned ?? this.client;
    if (!client) throw new DatasourceError("Connection is not open");
    try {
      await client.query(sql);
    } finally {
      if (this.pinned) {
        this.pinned = undefined;
        await this.releaseClient(client);
      }
    }
  }

  private async setup(client: IPgClient): Promise<void> {
    if (this.schema) await client.query(`SET search_path TO ${this.schema}`);
  }

  private async checkout(): Promise<IPgClient> {
    this.ensureOpen();
    if (this.pinned) return this.pinned;
    if (this.client) return this.client;
    const client = await this.pool!.connect();
    await this.setup(client);
    return client;
  }

  private async releaseClient(client: IPgClient): Promise<void> {
    if (client === this.pinned) return;
    client.release?.();
  }
}
