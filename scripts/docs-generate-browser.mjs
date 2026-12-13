import { register } from "@deterministic-code/datasources-code-generators/common/sql-dialect";
import { MysqlDriver } from "@deterministic-code/datasources-mysql";
import { OracleDriver } from "../typescript/providers/oracle/src/index.ts";
import { PostgresDriver } from "@deterministic-code/datasources-postgres";
import { SqlServerDriver } from "../typescript/providers/sqlserver/src/index.ts";
import { SqliteDriver } from "@deterministic-code/datasources-sqlite";
import { generateFromFiles } from "../cli/src/generate/docsGenerate.ts";

register("sqlite", new SqliteDriver());
register("postgres", new PostgresDriver());
register("mysql", new MysqlDriver());
register("sqlserver", new SqlServerDriver());
register("oracle", new OracleDriver());

export { generateFromFiles };
