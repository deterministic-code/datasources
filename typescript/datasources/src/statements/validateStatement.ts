import { DefaultStatementTextRenderer } from "./DefaultStatementTextRenderer.ts";
import { StatementParser } from "./StatementParser.ts";

export type StatementCheck = {
  kind: string;
  rendered: string;
  matches: boolean;
};

export const validateStatement = (sql: string): StatementCheck => {
  const statement = StatementParser.parse(sql);
  const rendered = DefaultStatementTextRenderer.instance.render(statement);
  return { kind: statement.constructor.name, rendered, matches: rendered === sql };
};
