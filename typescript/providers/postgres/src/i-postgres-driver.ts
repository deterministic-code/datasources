import type { Parameter } from "@deterministic-code/datasources";
import QueryStream from "pg-query-stream";
import type { Cells, Scalar, Wire } from "./scalar.ts";

export interface PostgresExecuteResult {
  rowsAffected: number;
  result?: Scalar;
  parameters?: Parameter[];
}

export interface PgQueryResult {
  rowCount: number | null;
  rows: Cells[];
}

export interface IPgClient {
  connect(): Promise<void>;
  query(text: string, values?: Wire[]): Promise<PgQueryResult>;
  rows(text: string, values?: Wire[]): AsyncIterable<Cells>;
  end(): Promise<void>;
  release?: () => void;
}

export interface IPgPool {
  connect(): Promise<IPgClient>;
  end(): Promise<void>;
}

export type PgCreatePool = (url: string) => IPgPool;

interface PgNativeClient {
  connect?: () => Promise<void>;
  query(text: string, values?: Wire[]): Promise<PgQueryResult>;
  query(query: QueryStream): AsyncIterable<Cells>;
  end(): Promise<void>;
  release?: () => void;
}

export type PgClientCtor = new (options: {
  connectionString: string;
}) => IPgClient;

type PgNativeCtor = new (options: { connectionString: string }) => PgNativeClient;

type PgNativePool = {
  connect(): Promise<PgNativeClient>;
  end(): Promise<void>;
};

type PgNativePoolCtor = new (options: { connectionString: string }) => PgNativePool;

export type PgModule = {
  Client: PgNativeCtor;
  Pool?: PgNativePoolCtor;
  types?: { setTypeParser: (oid: number, parser: (value: string) => number) => void };
  default?: {
    Client: PgNativeCtor;
    Pool?: PgNativePoolCtor;
    types?: { setTypeParser: (oid: number, parser: (value: string) => number) => void };
  };
};

const setDecimalParser = (imported: PgModule) => {
  const types = imported.types ?? imported.default?.types;
  types?.setTypeParser(1700, (value) => Number(value));
};

const wrapClient = (inner: PgNativeClient, pooled: boolean): IPgClient => ({
  connect: () => (inner.connect ? inner.connect() : Promise.resolve()),
  query: (text, values) => inner.query(text, values),
  rows: (text, values) => inner.query(new QueryStream(text, values ?? [])),
  end: () => pooled ? Promise.resolve(inner.release?.()) : inner.end(),
  release: pooled ? () => inner.release?.() : undefined,
});

export const pgClient = (imported: PgModule): PgClientCtor => {
  setDecimalParser(imported);
  const Client = imported.default?.Client ?? imported.Client;
  return class implements IPgClient {
    private readonly inner: IPgClient;
    constructor(options: { connectionString: string }) {
      this.inner = wrapClient(new Client(options), false);
    }
    connect(): Promise<void> {
      return this.inner.connect();
    }
    query(text: string, values?: Wire[]): Promise<PgQueryResult> {
      return this.inner.query(text, values);
    }
    rows(text: string, values?: Wire[]): AsyncIterable<Cells> {
      return this.inner.rows(text, values);
    }
    end(): Promise<void> {
      return this.inner.end();
    }
  };
};

export const pgPool = (imported: PgModule): PgCreatePool => (url: string) => {
  setDecimalParser(imported);
  const Pool = imported.default?.Pool ?? imported.Pool;
  if (!Pool) throw new Error("pg Pool is required");
  const pool = new Pool({ connectionString: url });
  return {
    connect: async () => wrapClient(await pool.connect(), true),
    end: () => pool.end(),
  };
};
