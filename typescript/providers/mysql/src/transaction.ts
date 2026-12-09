import {
  IsolationLevel,
  type ITransaction,
  type IsolationLevelName,
} from "@deterministic-code/datasources";
import type { MysqlConnection } from "./connection.ts";

export class MysqlTransaction implements ITransaction {
  constructor(
    readonly connection: MysqlConnection,
    readonly isolation: IsolationLevelName = IsolationLevel.ReadCommitted,
  ) {}

  commit(): Promise<void> {
    return this.connection.finish("COMMIT");
  }

  abort(): Promise<void> {
    return this.connection.finish("ROLLBACK");
  }
}
