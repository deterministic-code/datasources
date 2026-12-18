import type { Value, Cells } from "./converters/Value.ts";
import { DatasourceError } from "./DatasourceError.ts";
import type { Response } from "./Response.ts";
import type { IWhere } from "./statements/IWhere.ts";
import { ExecuteStoredProcedureStatement } from "./statements/ExecuteStoredProcedureStatement.ts";
import type { CRUDRepository } from "./CRUDRepository.ts";
import type { CRUDRepositoryOptions } from "./CRUDRepositoryOptions.ts";
import type { ICommand } from "./ICommand.ts";
import { execute } from "./ICommand.ts";
import type { IBulkWriteStrategy } from "./IBulkWriteStrategy.ts";
import { repositoryParts } from "./CRUDRepositoryBuilder.ts";
import { afterBulkWrite } from "./BulkWriteEnrichment.ts";
import { ParameterDirection } from "./ParameterDirection.ts";
import type { Parameter } from "./Parameter.ts";

const empty = (): Response => ({ result: null, rowsAffected: 0 });

const json = (rows: Cells[]): string => `[${rows.map(object).join(",")}]`;

const object = (row: Cells): string =>
  `{${Object.entries(row)
    .sort(([left], [right]) => left.localeCompare(right))
    .map(([key, value]) => `${quote(key)}:${scalar(value)}`)
    .join(",")}}`;

const scalar = (value: Value): string => {
  if (value === null || value === undefined) return "null";
  if (typeof value === "boolean") return value ? "true" : "false";
  if (typeof value === "number") return Number.isFinite(value) ? JSON.stringify(value) : fail();
  if (typeof value === "bigint") return value.toString();
  if (typeof value === "string") return quote(value);
  if (value instanceof Date) return quote(roundTrip(value));
  if (value instanceof Uint8Array) return quote(base64(value));
  return fail();
};

const fail = (): string => {
  throw new DatasourceError("Unsupported bulk payload value");
};

const roundTrip = (date: Date): string =>
  date.toISOString().replace(/\.(\d{3})Z$/, (_, fraction: string) => `.${fraction}0000Z`);

const base64 = (bytes: Uint8Array): string =>
  btoa(Array.from(bytes, (byte) => String.fromCharCode(byte)).join(""));

const quote = (text: string): string => {
  let result = "\"";
  for (const ch of text) {
    result += ({
      "\\": "\\\\",
      "\"": "\\\"",
      "\b": "\\b",
      "\f": "\\f",
      "\n": "\\n",
      "\r": "\\r",
      "\t": "\\t",
    }[ch] ?? (ch < " " ? `\\u${ch.charCodeAt(0).toString(16).padStart(4, "0")}` : ch));
  }
  return `${result}"`;
};

export class StoredProcedureBulkWriteStrategy<T extends object> implements IBulkWriteStrategy<T> {
  repo!: CRUDRepository<T>;
  command!: ICommand;
  options!: CRUDRepositoryOptions<T>;
  private readColumns: readonly string[] = [];
  private physicalNames: Record<string, string> = {};

  attach = (command: ICommand, options: CRUDRepositoryOptions<T>): void => {
    this.command = command;
    this.options = options;
    this.readColumns = repositoryParts(command.connection, options).statements.readColumns;
    this.physicalNames = Object.fromEntries(this.readColumns.map((name) => [name, this.column(name)]));
  };

  constructor(
    private readonly createName: string,
    private readonly updateName: string,
    private readonly deleteName: string,
  ) {}

  create = (items: T[]): Promise<Response> => this.then(this.call(this.createName, items, true), items, "create");

  update = (items: T[], _byWhere: IWhere | undefined): Promise<Response> =>
    this.then(this.call(this.updateName, items), items, "update");

  delete = (items: T[], _byWhere: IWhere | undefined): Promise<Response> =>
    this.then(this.call(this.deleteName, items), items, "delete");

  private then = async (write: Promise<Response>, items: T[], mode: "create" | "update" | "delete"): Promise<Response> => {
    const response = await write;
    await afterBulkWrite(this.repo, this.options, items, mode);
    return response;
  };

  private call = async (name: string, items: T[], generated = false): Promise<Response> => {
    if (items.length === 0) return empty();
    const payload = { name: "payload", value: json(items.map((item) => this.rowOf(item, generated))) };
      const parameters: Parameter[] = generated && this.ids().length === 1
      ? [payload, { name: "ids", value: null, direction: ParameterDirection.InputOutput }]
      : [payload];
    const response = await execute(this.command, new ExecuteStoredProcedureStatement(name, parameters), parameters);
    if (generated) this.applyIds(items, response.parameters);
    return response;
  };

  private ids = (): readonly string[] => this.options.ids ?? this.repo.ids ?? ["id"];

  private rowOf = (item: T, create = false): Cells => {
    const stored = this.reverse(item);
    const byName: Cells = { ...stored };
    for (const [key, value] of Object.entries(stored)) byName[this.column(key)] = value;
    const row: Cells = {};
    for (const name of this.readColumns) {
      const physical = this.physicalNames[name] ?? this.column(name);
      if (create && this.identity(name) && !assigned(stored[name] ?? stored[this.ids()[0]!])) continue;
      row[physical] = byName[name] ?? byName[physical] ?? null;
    }
    return row;
  };

  private identity = (column: string): boolean => this.ids().length === 1 && this.ids()[0] === column;

  private applyIds = (items: T[], parameters?: Parameter[]): void => {
    if (this.ids().length !== 1) return;
    const found = parameters?.find((parameter) => parameter.name === "ids");
    const list = parseIds(found?.value);
    const column = this.ids()[0]!;
    for (let index = 0; index < items.length && index < list.length; index++)
      stamp(items[index], column, list[index]!);
  };

  private column = (property: string): string => this.options.propertyMappings?.map(property) ?? property;

  private reverse = (item: T): Cells => {
    const row = this.repo.objectConverter!.reverseConvert(item);
    return this.repo.rowConverter ? this.repo.rowConverter.reverseConvert(row) : row;
  };
}

const assigned = (value: Value | undefined): boolean => {
  if (value === null || value === undefined) return false;
  if (value === 0 || value === 0n) return false;
  if (typeof value === "string") return value.length > 0;
  return true;
};

const parseIds = (value: Value | undefined): number[] => {
  const text =
    typeof value === "string" ? value.trim()
    : typeof value === "number" || typeof value === "bigint" ? String(value)
    : "";
  if (text === "" || text === "[]" || text === "null") return [];
  return text
    .replace(/^\[/, "")
    .replace(/\]$/, "")
    .split(",")
    .map((part) => part.trim())
    .filter(Boolean)
    .map((part) => Number(part));
};

const stamp = <T extends object>(item: T, column: string, id: number): void => {
  const key =
    column in item
      ? column
      : (Object.keys(item).find((name) => name.toLowerCase() === column.toLowerCase()) ?? column);
  (item as Record<string, Value>)[key] = id;
};
