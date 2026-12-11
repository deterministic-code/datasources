import { DefaultStatementTextRenderer } from "./DefaultStatementTextRenderer.ts";
import { StatementParser } from "./StatementParser.ts";

export type StatementTree =
  | string
  | number
  | boolean
  | null
  | StatementTree[]
  | { [key: string]: StatementTree };

export type StatementCheck = {
  kind: string;
  statement: StatementTree;
  rendered: string;
  matches: boolean;
};

const fieldsOf = (value: object): { [key: string]: StatementTree } => {
  const fields: { [key: string]: StatementTree } = {};
  for (const key of Object.keys(value)) {
    const child = (value as { [key: string]: unknown })[key];
    if (typeof child === "function" || child === undefined) continue;
    fields[key] = statementTree(child);
  }
  return fields;
};

const statementTree = (value: unknown): StatementTree =>
  value === null || typeof value !== "object"
    ? (value as StatementTree)
    : Array.isArray(value)
      ? value.map(statementTree)
      : node(value);

const node = (value: object): StatementTree => {
  const fields = fieldsOf(value);
  const name = value.constructor.name;
  return name === "Object" ? fields : { kind: name, ...fields };
};

export const validateStatement = (sql: string): StatementCheck => {
  const statement = StatementParser.parse(sql);
  const rendered = DefaultStatementTextRenderer.instance.render(statement);
  return {
    kind: statement.constructor.name,
    statement: statementTree(statement),
    rendered,
    matches: rendered === sql,
  };
};
