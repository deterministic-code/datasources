import type { MysqlCreateConnection, MysqlCreatePool } from "./i-mysql-engine.ts";

export interface MysqlConnectionOptions {
  url?: string;
  connect?: MysqlCreateConnection;
  pool?: MysqlCreatePool;
}
