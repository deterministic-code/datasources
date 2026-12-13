import type {
  CreateBulkCreateStoredProcedureStatement,
  CreateBulkDeleteStoredProcedureStatement,
  CreateBulkUpdateStoredProcedureStatement,
  CreateCreateStoredProcedureStatement,
  CreateDeleteStoredProcedureStatement,
  CreateNestedReadStoredProcedureStatement,
  CreateReadStoredProcedureStatement,
  CreateUpdateStoredProcedureStatement,
  RoutineParameter,
} from "@deterministic-code/datasources";
import { DefaultStatementTextRenderer } from "@deterministic-code/datasources";
import { columnTypes } from "./columnTypes.ts";
import { PostgresDriver } from "./PostgresDriver.ts";

const typeOf = (parameter: RoutineParameter): string => PostgresDriver.nativeParam(parameter);
const param = (parameters: readonly RoutineParameter[], name: string, proc: string): RoutineParameter =>
  parameters.find((p) => p.name === name) ?? (() => { throw new Error(`${proc}: missing parameter "${name}"`); })();

const params = (list: readonly RoutineParameter[]): string =>
  list.map((p) => `  ${p.name} ${typeOf(p)}`).join(",\n");

const binary = (parameter: RoutineParameter): boolean => parameter.type.toLowerCase() === "binary";

const jsonType = (parameter: RoutineParameter): string =>
  binary(parameter) ? "text" : columnTypes[parameter.type] ?? parameter.type;

const quote = (name: string): string => PostgresDriver.quote(name);

const matchOf = (match: readonly string[] | undefined, key: string): readonly string[] =>
  match && match.length > 0 ? match : [key];

const recordset = (columns: readonly RoutineParameter[]): string =>
  columns.map((c) => `${quote(c.name)} ${jsonType(c)}`).join(", ");

const insertColumns = (columns: readonly RoutineParameter[]): string =>
  columns.map((c) => quote(c.name)).join(", ");

const selectList = (columns: readonly RoutineParameter[]): string =>
  columns.map((c) => binary(c) ? `decode(${quote(c.name)}, 'base64')` : quote(c.name)).join(", ");

const assign = (column: RoutineParameter): string =>
  binary(column)
    ? `${quote(column.name)} = decode(x.${quote(column.name)}, 'base64')`
    : `${quote(column.name)} = x.${quote(column.name)}`;

const pred = (proc: string, columns: readonly string[]): string =>
  columns.map((column) => `t.${column} = ${proc}.${column}`).join(" AND ");

export class PostgresStoredProcedureStatementRenderer {
  renderCreate(statement: CreateCreateStoredProcedureStatement): string {
    return `CREATE OR REPLACE FUNCTION ${statement.name}(
${params(statement.parameters)}
) RETURNS ${PostgresDriver.nativeSpec(statement.keyType)} LANGUAGE plpgsql AS $$
DECLARE
  new_id ${PostgresDriver.nativeSpec(statement.keyType)};
BEGIN
  INSERT INTO ${PostgresDriver.quote(statement.table)} (${statement.parameters.map((p) => p.name).join(", ")})
  VALUES (${statement.parameters.map((p) => p.name).join(", ")})
  RETURNING ${statement.key} INTO new_id;
  RETURN new_id;
END;
$$`;
  }

  renderNestedRead(statement: CreateNestedReadStoredProcedureStatement): string {
    const select = DefaultStatementTextRenderer.instance.render(statement.select);
    const signature = statement.arguments
      .map((argument) => `${argument.parameter.name} ${typeOf(argument.parameter)}`)
      .join(", ");
    return `CREATE OR REPLACE FUNCTION ${statement.name}(${signature}) RETURNS SETOF RECORD
LANGUAGE sql AS $$ ${select}; $$`;
  }

  renderRead(statement: CreateReadStoredProcedureStatement): string {
    const aliased = statement.columns.map((c) => `t.${c}`).join(", ");
    if (statement.byProperties.length === 0) {
      return `CREATE OR REPLACE FUNCTION ${statement.name}() RETURNS SETOF ${PostgresDriver.quote(statement.table)}
LANGUAGE sql AS $$ SELECT ${aliased} FROM ${PostgresDriver.quote(statement.table)} t ORDER BY t.${statement.key}; $$`;
    }
    let signature = "";
    for (const column of statement.byProperties) {
      if (signature !== "") signature += ", ";
      signature += `${column} ${typeOf(param(statement.parameters, column, statement.name))}`;
    }
    const table = PostgresDriver.quote(statement.table);
    return `CREATE OR REPLACE FUNCTION ${statement.name}(${signature}) RETURNS SETOF ${table}
LANGUAGE sql AS $$ SELECT ${aliased} FROM ${table} t WHERE ${pred(statement.name, statement.byProperties)}; $$`;
  }

  renderUpdate(statement: CreateUpdateStoredProcedureStatement): string {
    const sets = statement.writable.map((c) => `    ${c} = ${statement.name}.${c}`);
    if (statement.auditUpdated !== undefined) {
      const auditParam = statement.parameters.find((p) => p.name.includes("new_updated"));
      if (auditParam) sets.push(`    ${statement.auditUpdated} = ${statement.name}.${auditParam.name}`);
    }
    const by = statement.byProperties.length > 0 ? statement.byProperties : [statement.key];
    return `CREATE OR REPLACE FUNCTION ${statement.name}(
${params(statement.parameters)}
) RETURNS INT LANGUAGE plpgsql AS $$
DECLARE
  affected INT;
BEGIN
  UPDATE ${PostgresDriver.quote(statement.table)} t
  SET
${sets.join(",\n")}
  WHERE ${pred(statement.name, by)};
  GET DIAGNOSTICS affected = ROW_COUNT;
  RETURN affected;
END;
$$`;
  }

  renderDelete(statement: CreateDeleteStoredProcedureStatement): string {
    const by = statement.byProperties.length > 0 ? statement.byProperties : [statement.key];
    const signature = by
      .map((c) => `${c} ${typeOf(param(statement.parameters, c, statement.name))}`)
      .join(", ");
    return `CREATE OR REPLACE FUNCTION ${statement.name}(${signature}) RETURNS INT LANGUAGE plpgsql AS $$
DECLARE
  affected INT;
BEGIN
  DELETE FROM ${PostgresDriver.quote(statement.table)} t WHERE ${pred(statement.name, by)};
  GET DIAGNOSTICS affected = ROW_COUNT;
  RETURN affected;
END;
$$`;
  }

  renderBulkCreate(statement: CreateBulkCreateStoredProcedureStatement): string {
    const insert = `  INSERT INTO ${PostgresDriver.quote(statement.table)} (${insertColumns(statement.columns)})
    SELECT ${selectList(statement.columns)}
    FROM jsonb_to_recordset(${statement.payload.name}) AS x(${recordset(statement.columns)})`;
    if (!statement.returnsIds)
      return `CREATE OR REPLACE PROCEDURE ${statement.name}(${statement.payload.name} jsonb)
LANGUAGE plpgsql AS $$
BEGIN
${insert};
END;
$$`;
    const key = quote(statement.key);
    return `CREATE OR REPLACE PROCEDURE ${statement.name}(${statement.payload.name} jsonb, INOUT ids jsonb DEFAULT NULL)
LANGUAGE plpgsql AS $$
BEGIN
  WITH inserted AS (
${insert}
    RETURNING ${key}
  )
  SELECT COALESCE(jsonb_agg(${key}), '[]'::jsonb) INTO ids FROM inserted;
END;
$$`;
  }

  renderBulkUpdate(statement: CreateBulkUpdateStoredProcedureStatement): string {
    const match = matchOf(statement.match, statement.key);
    const sets = statement.columns
      .filter((c) => !match.includes(c.name))
      .map(assign)
      .join(", ");
    const where = match.map((name) => `t.${quote(name)} = x.${quote(name)}`).join(" AND ");
    return `CREATE OR REPLACE PROCEDURE ${statement.name}(${statement.payload.name} jsonb)
LANGUAGE plpgsql AS $$
BEGIN
  UPDATE ${PostgresDriver.quote(statement.table)} t SET
    ${sets}
  FROM jsonb_to_recordset(${statement.payload.name}) AS x(${recordset(statement.columns)})
  WHERE ${where};
END;
$$`;
  }

  renderBulkDelete(statement: CreateBulkDeleteStoredProcedureStatement): string {
    const match = matchOf(statement.match, statement.key);
    const columns = match.map((name) => statement.columns.find((c) => c.name === name)
      ?? (() => { throw new Error(`${statement.name}: missing key column "${name}"`); })());
    const where = match.map((name) => `t.${quote(name)} = x.${quote(name)}`).join(" AND ");
    return `CREATE OR REPLACE PROCEDURE ${statement.name}(${statement.payload.name} jsonb)
LANGUAGE plpgsql AS $$
BEGIN
  DELETE FROM ${PostgresDriver.quote(statement.table)} t
  USING jsonb_to_recordset(${statement.payload.name}) AS x(${recordset(columns)})
  WHERE ${where};
END;
$$`;
  }
}
