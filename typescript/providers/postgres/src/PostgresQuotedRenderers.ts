import {
  CreateIndexStatement,
  CreateIndexStatementTextRenderer,
  DropIndexStatement,
  DropIndexStatementTextRenderer,
  DropTableStatementTextRenderer,
  type ForeignKeyStatement,
} from "@deterministic-code/datasources";
import { PostgresDriver } from "./PostgresDriver.ts";
import { fitPostgresIdentifier } from "./PostgresIdentifier.ts";

export class PostgresDropTableStatementRenderer extends DropTableStatementTextRenderer {
  protected override quote(name: string): string {
    return PostgresDriver.quote(name);
  }
}

export class PostgresCreateIndexStatementRenderer extends CreateIndexStatementTextRenderer {
  override render(statement: CreateIndexStatement): string {
    const name = this.quote(fitPostgresIdentifier(statement.name));
    const table = this.quote(statement.table);
    const columns = statement.columns.map((column) => this.quote(column)).join(", ");
    return `CREATE ${statement.unique ? "UNIQUE " : ""}INDEX ${name} ON ${table} (${columns})`;
  }

  protected override quote(name: string): string {
    return PostgresDriver.quote(name);
  }
}

export class PostgresDropIndexStatementRenderer extends DropIndexStatementTextRenderer {
  override render(statement: DropIndexStatement): string {
    return `DROP INDEX IF EXISTS ${this.quote(fitPostgresIdentifier(statement.name))}`;
  }

  protected override quote(name: string): string {
    return PostgresDriver.quote(name);
  }
}

export class PostgresForeignKeyStatementRenderer {
  render(statement: ForeignKeyStatement): string {
    const table = PostgresDriver.quote(statement.table);
    const name = PostgresDriver.quote(fitPostgresIdentifier(statement.name));
    if (statement.kind === "drop") return `ALTER TABLE ${table} DROP CONSTRAINT ${name}`;
    const cols = statement.columns.map(PostgresDriver.quote).join(", ");
    const refs = statement.referencesColumns.map(PostgresDriver.quote).join(", ");
    return `ALTER TABLE ${table} ADD CONSTRAINT ${name} FOREIGN KEY (${cols}) REFERENCES ${PostgresDriver.quote(statement.referencesTable)} (${refs})`;
  }
}
