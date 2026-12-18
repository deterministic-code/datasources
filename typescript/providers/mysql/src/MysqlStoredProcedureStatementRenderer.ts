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
import { MysqlDriver } from "./MysqlDriver.ts";
import { columnTypes } from "./columnTypes.ts";

const typeOf = (parameter: RoutineParameter): string => MysqlDriver.nativeParam(parameter);
const param = (parameters: readonly RoutineParameter[], name: string, proc: string): RoutineParameter =>
  parameters.find((p) => p.name === name) ?? (() => { throw new Error(`${proc}: missing parameter "${name}"`); })();

const params = (list: readonly RoutineParameter[]): string =>
  list.map((p) => `  IN ${p.name} ${typeOf(p)}`).join(",\n");

const where = (columns: readonly string[]): string =>
  columns.map((c) => `t.${c} = ${c}`).join(" AND ");

const binary = (parameter: RoutineParameter): boolean => parameter.type.toLowerCase() === "binary";

const jsonType = (parameter: RoutineParameter): string =>
  binary(parameter) ? "TEXT" : columnTypes[parameter.type] ?? parameter.type;

const quote = (name: string): string => MysqlDriver.quote(name);

const qualified = (alias: string, name: string): string => `${alias}.${quote(name)}`;

const matchOf = (match: readonly string[] | undefined, key: string): readonly string[] =>
  match && match.length > 0 ? match : [key];

const jsonColumns = (columns: readonly RoutineParameter[]): string =>
  columns.map((c) => `${quote(c.name)} ${jsonType(c)} PATH '$.${c.name}'`).join(", ");

const insertColumns = (columns: readonly RoutineParameter[]): string =>
  columns.map((c) => quote(c.name)).join(", ");

const selectList = (columns: readonly RoutineParameter[]): string =>
  columns.map((c) => binary(c) ? `FROM_BASE64(${quote(c.name)})` : quote(c.name)).join(", ");

const assign = (column: RoutineParameter, alias: string): string =>
  binary(column)
    ? `${qualified("c", column.name)} = FROM_BASE64(${qualified(alias, column.name)})`
    : `${qualified("c", column.name)} = ${qualified(alias, column.name)}`;

const text = (parameter: RoutineParameter | undefined): boolean => parameter?.type.toLowerCase() === "string";

const equal = (column: RoutineParameter | undefined, name: string): string => {
  const left = qualified("c", name);
  const right = qualified("payload_rows", name);
  return text(column)
    ? `${left} COLLATE utf8mb4_0900_ai_ci = ${right} COLLATE utf8mb4_0900_ai_ci`
    : `${left} = ${right}`;
};

const procedure = (name: string, signature: string, body: string): string =>
  `DROP PROCEDURE IF EXISTS ${name};
GO
CREATE PROCEDURE ${name}(${signature})
BEGIN
${body}
END;`;

export class MysqlStoredProcedureStatementRenderer {
  renderCreate(statement: CreateCreateStoredProcedureStatement): string {
    const generated = statement.generatedKey;
    const insertCols = generated ? statement.columns : statement.parameters.map((p) => p.name);
    const vals = generated
      ? statement.columns.map((c) => (c === statement.key ? "new_id" : c))
      : statement.parameters.map((p) => p.name);
    const body = generated
      ? `  DECLARE new_id VARCHAR(36);
  SET new_id = UUID();
  INSERT INTO ${MysqlDriver.quote(statement.table)} (${insertCols.join(", ")})
  VALUES (${vals.join(", ")});
  SELECT new_id AS ${statement.key};`
      : `  INSERT INTO ${MysqlDriver.quote(statement.table)} (${insertCols.join(", ")})
  VALUES (${vals.join(", ")});
  SELECT LAST_INSERT_ID() AS ${statement.key};`;
    return procedure(statement.name, `\n${params(statement.parameters)}\n`, body);
  }

  renderNestedRead(statement: CreateNestedReadStoredProcedureStatement): string {
    const select = DefaultStatementTextRenderer.instance.render(statement.select);
    const signature = statement.arguments
      .map((argument) => `IN ${argument.parameter.name} ${typeOf(argument.parameter)}`)
      .join(", ");
    return procedure(statement.name, signature, `  ${select};`);
  }

  renderRead(statement: CreateReadStoredProcedureStatement): string {
    const aliased = statement.columns.map((c) => `t.${c}`).join(", ");
    if (statement.byProperties.length === 0) {
      return procedure(
        statement.name,
        "",
        `  SELECT ${aliased} FROM ${MysqlDriver.quote(statement.table)} t ORDER BY t.${statement.key};`,
      );
    }
    const signature = statement.byProperties
      .map((c) => {
        const type = typeOf(param(statement.parameters, c, statement.name));
        return `IN ${c} ${type}`;
      })
      .join(", ");
    return procedure(
      statement.name,
      signature,
      `  SELECT ${aliased} FROM ${MysqlDriver.quote(statement.table)} t WHERE ${where(statement.byProperties)};`,
    );
  }

  renderUpdate(statement: CreateUpdateStoredProcedureStatement): string {
    const sets = statement.writable.map((c) => `    t.${c}     = ${c}`);
    if (statement.auditUpdated !== undefined) {
      const auditParam = statement.parameters.find((p) => p.name.includes("new_updated"));
      if (auditParam) sets.push(`    t.${statement.auditUpdated} = ${auditParam.name}`);
    }
    const by = statement.byProperties.length > 0 ? statement.byProperties : [statement.key];
    return procedure(
      statement.name,
      `\n${params(statement.parameters)}\n`,
      `  UPDATE ${MysqlDriver.quote(statement.table)} t
  SET
${sets.join(",\n")}
  WHERE ${where(by)};
  SELECT ROW_COUNT() AS affected;`,
    );
  }

  renderDelete(statement: CreateDeleteStoredProcedureStatement): string {
    const by = statement.byProperties.length > 0 ? statement.byProperties : [statement.key];
    const signature = by
      .map((c) => {
        const type = typeOf(param(statement.parameters, c, statement.name));
        return `IN ${c} ${type}`;
      })
      .join(", ");
    return procedure(
      statement.name,
      signature,
      `  DELETE t FROM ${MysqlDriver.quote(statement.table)} t WHERE ${where(by)};
  SELECT ROW_COUNT() AS affected;`,
    );
  }

  renderBulkCreate(statement: CreateBulkCreateStoredProcedureStatement): string {
    const signature = statement.returnsIds
      ? `IN ${statement.payload.name} ${typeOf(statement.payload)}, OUT ids JSON`
      : `IN ${statement.payload.name} ${typeOf(statement.payload)}`;
    const insert = `  INSERT INTO ${MysqlDriver.quote(statement.table)} (${insertColumns(statement.columns)})
  SELECT ${selectList(statement.columns)}
  FROM JSON_TABLE(${statement.payload.name}, '$[*]' COLUMNS (
    ${jsonColumns(statement.columns)}
  )) AS payload_rows;`;
    const body = statement.returnsIds
      ? `${insert}
  GET DIAGNOSTICS @n = ROW_COUNT;
  SET @first = LAST_INSERT_ID();
  SET ids = IFNULL((
    SELECT JSON_ARRAYAGG(@first + n.ord - 1)
    FROM JSON_TABLE(
      CONCAT('[', REPEAT('null,', GREATEST(@n, 1) - 1), 'null]'),
      '$[*]' COLUMNS (ord FOR ORDINALITY)
    ) AS n
    WHERE @n > 0 AND n.ord <= @n
  ), JSON_ARRAY());`
      : insert;
    return procedure(statement.name, signature, body);
  }

  renderBulkUpdate(statement: CreateBulkUpdateStoredProcedureStatement): string {
    const match = matchOf(statement.match, statement.key);
    const sets = statement.columns
      .filter((c) => !match.includes(c.name))
      .map((c) => assign(c, "payload_rows"))
      .join(", ");
    const on = match.map((name) => equal(statement.columns.find((column) => column.name === name), name)).join(" AND ");
    return procedure(
      statement.name,
      `IN ${statement.payload.name} ${typeOf(statement.payload)}`,
      `  UPDATE ${MysqlDriver.quote(statement.table)} c
  JOIN JSON_TABLE(${statement.payload.name}, '$[*]' COLUMNS (
    ${jsonColumns(statement.columns)}
  )) AS payload_rows ON ${on}
  SET ${sets};`,
    );
  }

  renderBulkDelete(statement: CreateBulkDeleteStoredProcedureStatement): string {
    const match = matchOf(statement.match, statement.key);
    const columns = match.map((name) => statement.columns.find((c) => c.name === name)
      ?? (() => { throw new Error(`${statement.name}: missing key column "${name}"`); })());
    const on = match.map((name) => equal(columns.find((column) => column.name === name), name)).join(" AND ");
    return procedure(
      statement.name,
      `IN ${statement.payload.name} ${typeOf(statement.payload)}`,
      `  DELETE c FROM ${MysqlDriver.quote(statement.table)} c JOIN JSON_TABLE(${statement.payload.name}, '$[*]' COLUMNS (${jsonColumns(columns)})) AS payload_rows ON ${on};`,
    );
  }
}
