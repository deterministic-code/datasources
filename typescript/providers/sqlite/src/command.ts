import {
  ArrayReader,
  CommandMiddlewareHost,
  FirstResultReader,
  Native,
  RebuildTableStatement,
  StatementTextRenderer,
  parametersToRecord,
  Response,
  splitStatements,
  statementParameters,
  StreamingReader,
  type Value,
  type Cells,
  type Scalar,
  type ICommand,
  type IReader,
  type IStatement,
  type Parameter,
  type Schema,
} from "@deterministic-code/datasources";
import type { SqliteConnection } from "./connection.ts";
import type { SqliteStatement } from "./i-sqlite-driver.ts";
import { reverse, SqliteRowTypeConverters } from "./converters/SqliteRowTypeConverters.ts";
import { SqliteStatementRenderer } from "./SqliteStatementRenderer.ts";

const bound = (parameters?: Parameter[]): Record<string, Scalar> => {
  const record = parametersToRecord(parameters);
  return Object.fromEntries(
    Object.entries(record).map(([name, value]) => [name, reverse(value)]),
  ) as Record<string, Scalar>;
};

const CACHE_LIMIT = 256;
const positional = new Map<string, { text: string; names: string[] }>();

const rewritePositional = (sql: string): { text: string; names: string[] } => {
  const hit = positional.get(sql);
  if (hit) return hit;
  const names: string[] = [];
  const text = sql.replace(/\$([A-Za-z_][A-Za-z0-9_]*)/g, (_match, name: string) => {
    names.push(name);
    return "?";
  });
  const layout = { text, names };
  positional.set(sql, layout);
  if (positional.size > CACHE_LIMIT) positional.delete(positional.keys().next().value!);
  return layout;
};

const toSqlite = (sql: string, params: Record<string, Scalar>): { text: string; values: Scalar[] } => {
  const { text, names } = rewritePositional(sql);
  return { text, values: names.map((name) => params[name] ?? null) };
};

export class SqliteCommand extends CommandMiddlewareHost implements ICommand {
  private readonly statements: StatementTextRenderer;

  constructor(readonly connection: SqliteConnection, statements?: StatementTextRenderer) {
    super();
    this.statements = statements ?? new StatementTextRenderer(t => new SqliteStatementRenderer(t));
  }

  async executeReaderNative(
    text: Native,
    parameters?: Parameter[],
  ): Promise<IReader<Cells>> {
    return this.run(text.text, parameters, async (query, params) => {
      if (!query.trim()) return { value: new ArrayReader([]), rows: [] };
      this.connection.ensureOpen();
      const statements = splitStatements(query);
      if (statements.length === 0) return { value: new ArrayReader([]), rows: [] };
      const paramsBound = bound(params);
      let index = 0;
      let iter = this.iterate(statements[0] as string, paramsBound);
      return FirstResultReader.capture(
        new StreamingReader(
          async () => {
            const step = iter.next();
            return step.done ? undefined : step.value;
          },
          async () => {
            iter.return();
            index += 1;
            const sql = statements[index];
            if (!sql) return false;
            iter = this.iterate(sql, paramsBound);
            return true;
          },
          async () => {
            iter.return();
          },
        ),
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
    if (statement instanceof RebuildTableStatement) return this.executeRebuild(statement, parameters);
    return this.readsCell(statement)
      ? this.firstCell(statement, parameters)
      : this.executeNative(new Native(this.statements.render(statement)), parameters);
  }

  private async executeRebuild(statement: RebuildTableStatement, parameters?: Parameter[]): Promise<Response> {
    const sql = this.statements.render(statement);
    return this.run(sql, parameters, async (query, params) => {
      if (!query.trim()) return { value: new Response(null, 0, params), rows: [] };
      this.connection.ensureOpen();
      const db = this.connection.require();
      const previous = this.scalar("PRAGMA foreign_keys");
      db.exec("PRAGMA foreign_keys = OFF");
      db.exec("BEGIN");
      const restore = String(previous) === "0" ? "PRAGMA foreign_keys = OFF" : "PRAGMA foreign_keys = ON";
      try {
        const { changes, result } = this.apply(query, params);
        if (!this.foreignKeysOk() || !this.integrityOk()) {
          throw new Error("RebuildTableStatement failed integrity checks");
        }
        db.exec("COMMIT");
        db.exec(restore);
        return { value: new Response(result, changes, params), rows: [] };
      } catch (error) {
        try {
          db.exec("ROLLBACK");
        } catch {
          /* keep the original failure */
        }
        db.exec(restore);
        throw error;
      }
    });
  }

  private scalar(sql: string): Scalar {
    const row = (this.connection.require().prepare(sql) as ColumnStatement).get?.();
    if (row === undefined) return null;
    return (Object.values(row)[0] as Scalar) ?? null;
  }

  private foreignKeysOk(): boolean {
    const rows = this.connection.require().prepare("PRAGMA foreign_key_check").all();
    return rows.length === 0;
  }

  private integrityOk(): boolean {
    const value = this.scalar("PRAGMA integrity_check");
    return String(value).toLowerCase() === "ok";
  }

  async executeNative(text: Native, parameters?: Parameter[]): Promise<Response> {
    return this.run(text.text, parameters, async (query, params) => {
      if (!query.trim()) return { value: new Response(null, 0, params), rows: [] };
      this.connection.ensureOpen();
      const { changes, result } = this.apply(query, params);
      return { value: new Response(result, changes, params), rows: [] };
    });
  }

  private apply(query: string, params?: Parameter[]): { changes: number; result: Scalar } {
    const db = this.connection.require();
    const named = bound(params);
    let changes = 0;
    let result: Scalar = null;
    for (const sql of splitStatements(query)) {
      const names = new Set(statementParameters(sql));
      const used = Object.fromEntries(
        Object.entries(named).filter(([name]) => names.has(name.replace(/^[$:@]/, ""))),
      );
      const { text, values } = toSqlite(sql, used);
      const statement = db.prepare(text) as ColumnStatement;
      let columns: SqliteColumn[] = [];
      try {
        columns = statement.columns?.() ?? [];
      } catch {
        columns = [];
      }
      if (columns.length) {
        const row = statement.get?.(...values) as Cells | undefined;
        if (row) {
          result = (Object.values(row)[0] as Scalar) ?? null;
          changes += 1;
        }
      } else {
        const ran = statement.run(...values);
        changes += ran.changes;
      }
    }
    return { changes, result };
  }

  private iterate(sql: string, params: Record<string, Scalar>): IterableIterator<Cells> & {
    return(): IteratorResult<Cells>;
  } {
    const statement = this.connection.require().prepare(sql) as ColumnStatement;
    const columns = statement.columns?.() ?? [];
    const names = qualified(columns);
    const raw = names.some((name, index) => name !== columns[index]?.name)
      ? statement.raw?.(true).iterate(params)
      : undefined;
    const rows = raw ? namedRows(raw, names) : closable(statement.iterate(params));
    return converted(rows, this.schema);
  }
}

type SqliteColumn = { name: string; column: string | null; table: string | null; type?: string | null };

type ColumnStatement = SqliteStatement & {
  columns?: () => SqliteColumn[];
  get?: (...values: Scalar[]) => Cells | undefined;
  raw?: (enabled: boolean) => {
    iterate(params?: Record<string, Scalar>): IterableIterator<Value[]>;
  };
};

const converted = (
  iter: IterableIterator<Cells> & { return(): IteratorResult<Cells> },
  schema: Schema | null,
): IterableIterator<Cells> & { return(): IteratorResult<Cells> } => {
  const types = schema?.types();
  if (!types) return iter;
  return {
    next: () => {
      const step = iter.next();
      if (step.done || !step.value) return step;
      return {
        done: false,
        value: Object.fromEntries(
          Object.entries(step.value).map(([name, cell]) => {
            const converter = SqliteRowTypeConverters[types[name]!];
            return [name, converter ? converter.convert(cell) : cell];
          }),
        ),
      };
    },
    return: () => iter.return(),
    /* v8 ignore next 3 */
    [Symbol.iterator]() {
      return this;
    },
  };
};

const closable = (
  iter: IterableIterator<Cells>,
): IterableIterator<Cells> & { return(): IteratorResult<Cells> } => {
  const stop = iter.return ? iter.return.bind(iter) : undefined;
  const rows: IterableIterator<Cells> & { return(): IteratorResult<Cells> } = {
    next: () => {
      const step = iter.next();
      if (step.done || !step.value) return step;
      return { done: false, value: step.value };
    },
    return: () => {
      if (stop) stop();
      return { done: true, value: undefined };
    },
    /* v8 ignore next 3 */
    [Symbol.iterator]() {
      return rows;
    },
  };
  return rows;
};

const namedRows = (
  iter: IterableIterator<Value[]>,
  names: string[],
): IterableIterator<Cells> & { return(): IteratorResult<Cells> } => {
  /* v8 ignore next */
  const stop = iter.return ? iter.return.bind(iter) : undefined;
  const rows: IterableIterator<Cells> & { return(): IteratorResult<Cells> } = {
    next: () => {
      const step = iter.next();
      return step.done
        ? { done: true, value: undefined }
        : {
            done: false,
            value: Object.fromEntries(names.map((name, index) => [name, step.value[index] ?? null])),
          };
    },
    return: () => {
      /* v8 ignore next */
      if (stop) stop();
      return { done: true, value: undefined };
    },
    /* v8 ignore next 3 */
    [Symbol.iterator]() {
      return rows;
    },
  };
  return rows;
};

const qualified = (columns: SqliteColumn[]): string[] => {
  const names = columns.map((column) => column.name);
  const duplicated = new Set(names.filter((name, index) => names.indexOf(name) !== index));
  return duplicated.size === 0
    ? names
    : columns.map((column, index) =>
        duplicated.has(names[index]!) && column.table && column.column
          ? `${column.table}.${column.column}`
          : names[index]!
      );
};
