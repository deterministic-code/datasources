import { DropTriggerStatementTextRenderer, type DropTriggerStatement } from "@deterministic-code/datasources";
import { PostgresDriver } from "./PostgresDriver.ts";
import { fitPostgresIdentifier } from "./PostgresIdentifier.ts";

export class PostgresDropTriggerStatementRenderer extends DropTriggerStatementTextRenderer {
  override render(statement: DropTriggerStatement): string {
    return `DROP TRIGGER IF EXISTS ${PostgresDriver.quote(fitPostgresIdentifier(statement.name))} ON ${PostgresDriver.quote(statement.table)}`;
  }
}
