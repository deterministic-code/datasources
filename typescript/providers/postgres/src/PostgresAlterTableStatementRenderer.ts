import {
  AlterTableStatementTextRenderer,
  type AlterAction,
  type Column,
  type ITableConstraint,
  type NotNull,
} from "@deterministic-code/datasources";
import { PostgresDriver } from "./PostgresDriver.ts";
import { fitPostgresConstraint, fitPostgresIdentifier } from "./PostgresIdentifier.ts";

export class PostgresAlterTableStatementRenderer extends AlterTableStatementTextRenderer {
  protected quote(name: string): string {
    return PostgresDriver.quote(name);
  }

  protected typeName(column: Column): string {
    return PostgresDriver.nativeType(column);
  }

  protected columnDefault(column: Column): string {
    return column.default == null
      ? ""
      : column.default.name == null
        ? ` DEFAULT ${PostgresDriver.nativeDefault(column)}`
        : ` CONSTRAINT ${this.quote(fitPostgresIdentifier(column.default.name))} DEFAULT ${PostgresDriver.nativeDefault(column)}`;
  }

  protected override constraint(constraint: ITableConstraint): string {
    return super.constraint(fitPostgresConstraint(constraint));
  }

  protected override notNullSql(value?: NotNull): string {
    return value == null
      ? ""
      : value.name == null
        ? " NOT NULL"
        : ` CONSTRAINT ${this.quote(fitPostgresIdentifier(value.name))} NOT NULL`;
  }

  protected override actionSql(action: AlterAction): string {
    if (action.kind === "alterColumn") return this.postgresAlter(action.column);
    if (action.kind === "dropConstraint") return `DROP CONSTRAINT ${this.quote(fitPostgresIdentifier(action.name))}`;
    return super.actionSql(action);
  }

  private postgresAlter(column: Column): string {
    const name = this.quote(column.name);
    const defaultSql =
      column.default == null
        ? `ALTER COLUMN ${name} DROP DEFAULT`
        : `ALTER COLUMN ${name} SET DEFAULT ${PostgresDriver.nativeDefault(column)}`;
    const nullSql =
      column.notNull == null
        ? `ALTER COLUMN ${name} DROP NOT NULL`
        : `ALTER COLUMN ${name} SET NOT NULL`;
    return `ALTER COLUMN ${name} TYPE ${this.typeName(column)}, ${defaultSql}, ${nullSql}`;
  }
}
