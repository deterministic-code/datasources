import {
  ArrayReader,
  CommandMiddlewareHost,
  FirstResultReader,
  Native,
  ParameterDirection,
  StatementTextRenderer,
  Response,
  splitStatements,
  statementParameters,
  statementReader,
  type Cells,
  type ICommand,
  type IReader,
  type IStatement,
  type Parameter,
} from "@deterministic-code/datasources";
import { bindParameters, toPostgres } from "./bind.ts";
import type { PostgresConnection } from "./connection.ts";
import type { IPgClient, PostgresExecuteResult } from "./i-postgres-driver.ts";
import type { Scalar } from "./scalar.ts";
import { PostgresStatementRenderer } from "./PostgresStatementRenderer.ts";

export class PostgresCommand extends CommandMiddlewareHost implements ICommand {
  private readonly statements: StatementTextRenderer;

  constructor(readonly connection: PostgresConnection, statements?: StatementTextRenderer) {
    super();
    this.statements = statements ?? new StatementTextRenderer(t => new PostgresStatementRenderer(t));
  }

  async executeReaderNative(
    text: Native,
    parameters?: Parameter[],
  ): Promise<IReader<Cells>> {
    return this.run(text.text, parameters, async (query, params) => {
      if (!query.trim()) return { value: new ArrayReader([]), rows: [] };
      const statements = splitStatements(query);
      if (statements.length === 0) return { value: new ArrayReader([]), rows: [] };
      const bound = bindParameters(params);
      return this.connection.withSession((client) =>
        FirstResultReader.capture(statementReader(statements, (sql) => this.query(client, sql, bound))),
      );
    });
  }

  async executeReaderStatement(
    statement: IStatement,
    parameters?: Parameter[],
  ): Promise<IReader<Cells>> {
    return this.executeReaderNative(new Native(this.statements.render(statement)), parameters);
  }

  async executeStatement(statement: IStatement, parameters?: Parameter[]): Promise<Response> {
    return this.readsCell(statement)
      ? this.firstCell(statement, parameters)
      : this.executeNative(new Native(this.statements.render(statement)), parameters);
  }

  async executeNative(text: Native, parameters?: Parameter[]): Promise<Response> {
    return this.run(text.text, parameters, async (query, params) => {
      if (!query.trim())
        return { value: new Response(null, 0, params), rows: [] };
      const named = bindParameters(params);
      let rowsAffected = 0;
      let result: Scalar = null;
      let parameters = params;
      for (const part of splitStatements(query)) {
        const names = new Set(statementParameters(part));
        const used = Object.fromEntries(
          Object.entries(named).filter(([name]) => names.has(name.replace(/^[$:@]/, ""))),
        );
        const executed = await this.runSql(part, used, params);
        rowsAffected += executed.rowsAffected;
        if (executed.result !== undefined && executed.result !== null) result = executed.result;
        parameters = executed.parameters ?? params;
      }
      return {
        value: new Response(result, rowsAffected, parameters),
        rows: [],
      };
    });
  }

  private async runSql(
    sql: string,
    params?: Record<string, Scalar>,
    parameters?: Parameter[],
  ): Promise<PostgresExecuteResult> {
    return this.connection.withSession(async (client) => {
    const { text, values } = toPostgres(sql, params);
    const queried = await client.query(text, values);
    const row = queried.rows[0];
    const cells = row ? Object.values(row) : [];
    return {
      rowsAffected: queried.rowCount ?? queried.rows.length,
      result: cells.length === 0 ? null : cellValue(cells[0] as Scalar | object),
      parameters: parameters?.map((parameter) => {
        if (!parameter.direction || parameter.direction === ParameterDirection.Input || !row)
          return parameter;
        const cells = row as Record<string, Scalar | object>;
        const cell = cells[parameter.name] ?? cells[parameter.name.toLowerCase()];
        if (cell === undefined) return parameter;
        return { ...parameter, value: cellValue(cell) };
      }),
    };
    });
  }

  private async *query(
    client: IPgClient,
    sql: string,
    params?: Record<string, Scalar>,
  ): AsyncIterable<Cells> {
    const { text, values } = toPostgres(sql, params);
    for await (const row of client.rows(text, values)) {
      yield Object.fromEntries(
        Object.entries(row).map(([name, value]) => [name, cellValue(value as Scalar | object)]),
      );
    }
  }
}

const cellValue = (cell: Scalar | object): Scalar => {
  if (cell instanceof Date || cell instanceof Uint8Array) return cell as Scalar;
  return cell !== null && typeof cell === "object" ? JSON.stringify(cell) : cell;
};
