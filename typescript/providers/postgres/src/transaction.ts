import {
  IsolationLevel,
  type ITransaction,
  type IsolationLevelName,
} from "@deterministic-code/datasources";
import type { PostgresConnection } from "./connection.ts";

export class PostgresTransaction implements ITransaction {
  constructor(
    readonly connection: PostgresConnection,
    readonly isolation: IsolationLevelName = IsolationLevel.ReadCommitted,
  ) {}

  commit(): Promise<void> {
    return this.connection.finish("COMMIT");
  }

  abort(): Promise<void> {
    return this.connection.finish("ROLLBACK");
  }
}
