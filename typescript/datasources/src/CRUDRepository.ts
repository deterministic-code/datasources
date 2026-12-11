import type { IConnection } from "./IConnection.ts";
import type { ICRUDRepository } from "./ICRUDRepository.ts";
import type { Response } from "./Response.ts";
import type { IWhere } from "./statements/IWhere.ts";
import type { Field } from "./builders/Field.ts";
import type { Scalar } from "./builders/Scalar.ts";
import type { IExpression } from "./statements/IExpression.ts";
import { Literal } from "./statements/Literal.ts";
import { DefaultStatementTextRenderer, InsertStatement, Operator, Where } from "./statements/index.ts";
import type { Value, Cells } from "./converters/Value.ts";
import type { Constructable } from "./converters/Constructable.ts";
import type { CRUDRepositoryOptions } from "./CRUDRepositoryOptions.ts";
import type { CRUDWriteOptions } from "./CRUDWriteOptions.ts";
import { repositoryParts } from "./CRUDRepositoryBuilder.ts";
import type { CRUDRepositoryStatements } from "./CRUDRepositoryStatements.ts";
import { MetaDataRowTypeConverter } from "./converters/MetaDataRowTypeConverter.ts";
import { enrichmentsOf, ReadonlyRepository } from "./ReadonlyRepository.ts";
import type { Enrichment } from "./Enrichment.ts";
import type { IReadonlyEnrichmentStrategy } from "./IReadonlyEnrichmentStrategy.ts";
import type { IReadonlyRepository } from "./IReadonlyRepository.ts";
import { LoadLevelOrderReadonlyEnrichmentStrategy } from "./LoadLevelOrderReadonlyEnrichmentStrategy.ts";
import { asRelated, StoredEnrichment } from "./StoredEnrichment.ts";
import { execute } from "./ICommand.ts";
import { DatasourceError } from "./DatasourceError.ts";
import { DefaultWriteEnrichmentStrategy } from "./DefaultWriteEnrichmentStrategy.ts";
import { lookupRow, type IWriteEnrichmentStrategy } from "./IWriteEnrichmentStrategy.ts";
import { UnitOfWorkTransaction } from "./UnitOfWorkTransaction.ts";
import type { IRepositoryTree } from "./IRepositoryTree.ts";
import { RepositoryTree } from "./RepositoryTree.ts";
import { RepositoryTreeNode } from "./RepositoryTreeNode.ts";

type Props = Record<string, Scalar | object>;

const assigned = (value: Value): boolean =>
  value !== null && value !== "" && value !== 0 && value !== 0n;

const listed = (list: readonly string[] | undefined, col: string, fallback: boolean): boolean =>
  list === undefined ? fallback : list.includes(col);

const writable = (
  key: string,
  columns: readonly string[],
  column: (property: string) => string,
): boolean =>
  columns.length === 0 || columns.includes(key) || columns.some((name) => column(name) === key);

const fieldsOf = (
  record: Cells,
  include: (col: string) => boolean,
  extras: Set<string>,
  cell: (property: string, value: Value, fieldsApplied: boolean) => Value,
  enrichmentInto: (name: string) => boolean,
  columns: readonly string[],
  column: (property: string) => string,
  omitNull = true,
): Field[] =>
  Object.entries(record)
    .filter(
      ([key, value]) =>
        include(key) &&
        (extras.has(key) || (writable(key, columns, column) && !enrichmentInto(key))) &&
        value !== undefined &&
        (!omitNull || value !== null),
    )
    .sort(([left], [right]) => left.localeCompare(right))
    .map(([name, value]) => ({ name, value: cell(name, value, true) as Scalar }));

const distinctColumns = (fields: Field[], column: (property: string) => string): void => {
  const seen = new Set<string>();
  for (const field of fields) {
    const name = column(field.name);
    if (seen.has(name)) throw new DatasourceError(`Column "${name}" is specified more than once`);
    seen.add(name);
  }
};

const isCells = (id: Scalar | Cells): id is Cells => typeof id === "object" && id !== null;

const scalarOf = (value: Scalar | object | undefined): Scalar | undefined =>
  value === undefined || value === null || typeof value === "object" ? undefined : value;


export class CRUDRepository<T = Cells>
  extends ReadonlyRepository<T>
  implements ICRUDRepository<T>
{
  readonly ids: readonly string[];
  private readonly createProperties?: readonly string[];
  private readonly updateProperties?: readonly string[];
  private readonly crudStatements: CRUDRepositoryStatements;
  readonly tree: IRepositoryTree;
  readonly write: IWriteEnrichmentStrategy<T>;
  private readonly requireOneRow: boolean;
  private get useTransaction(): boolean {
    return this.write.useTransaction;
  }

  constructor(type: Constructable<T>, connection: IConnection);
  constructor(connection: IConnection, options: CRUDRepositoryOptions<T>);
  constructor(
    typeOrConnection: Constructable<T> | IConnection,
    connectionOrOptions?: IConnection | CRUDRepositoryOptions<T>,
  ) {
    const options = connectionOrOptions as IConnection | CRUDRepositoryOptions<T>;
    const opened = repositoryParts(typeOrConnection, options);
    super(opened.built);
    this.ids = opened.built.ids;
    this.createProperties = (options as CRUDRepositoryOptions<T>).createProperties;
    this.updateProperties = (options as CRUDRepositoryOptions<T>).updateProperties;
    this.crudStatements = opened.statements;
    this.tree = new RepositoryTree(new RepositoryTreeNode(this, ""));
    this.write = (options as CRUDRepositoryOptions<T>).write ?? new DefaultWriteEnrichmentStrategy<T>();
    this.requireOneRow = (options as CRUDRepositoryOptions<T>).requireOneRow === true;
  }

  override addEnriched<TRelated extends object>(
    enrichment: Enrichment,
    via: IReadonlyRepository<TRelated>,
    strategy?: IReadonlyEnrichmentStrategy<T & object>,
  ): this {
    super.addEnriched(enrichment, via, strategy);
    const stored = lastEnrichment<T, TRelated>(this);
    stored.via = via;
    if ("create" in via && typeof via.create === "function")
      stored.persist = via as ICRUDRepository<TRelated>;
    return this;
  }

  addLinked<TRelated extends object, TLink extends object>(
    enrichment: Enrichment,
    via: IReadonlyRepository<TRelated>,
    link: ICRUDRepository<TLink>,
    strategy?: IReadonlyEnrichmentStrategy<T & object>,
  ): this {
    const chosen = strategy ?? new LoadLevelOrderReadonlyEnrichmentStrategy<T & object>();
    super.addEnriched(enrichment, via, strategy);
    const stored = lastEnrichment<T, TRelated, TLink>(this);
    stored.apply = (parents, sources) =>
      chosen.applyLinked(via, link, enrichment, parents as (T & object)[], sources);
    stored.link = link;
    return this;
  }

  create = (item: T): Promise<T> => this.inTransaction(() => this.createCore(item));

  update = (item: T, byWhere?: IWhere, options?: CRUDWriteOptions): Promise<Response> =>
    this.inTransaction(() => this.updateCore(item, byWhere, options));

  delete = (item: T, byWhere?: IWhere, options?: CRUDWriteOptions): Promise<Response> =>
    this.inTransaction(() => this.deleteCore(item, byWhere, options), this.requireOne(options) && this.enriched);

  private requireOne = (options?: CRUDWriteOptions): boolean =>
    options?.requireOneRow === true || this.requireOneRow;

  private ensureOneRow = (verb: string, response: Response): void => {
    if (response.rowsAffected !== 1) throw new DatasourceError(`${verb} affected ${response.rowsAffected} rows`);
  };

  private inTransaction = async <TResult>(write: () => Promise<TResult>, required = false): Promise<TResult> => {
    const connection = this.command().connection;
    if (!connection.isOpen) await connection.open();
    if (!required && !this.useTransaction) return write();
    const work = new UnitOfWorkTransaction(connection);
    await work.begin();
    try {
      const result = await write();
      await work.commit();
      return result;
    } catch (error) {
      await work.abort();
      throw error;
    }
  };

  private createCore = async (item: T): Promise<T> => {
    await this.insert(item);
    if (!this.enriched) return item;
    await this.write.persist(this.tree, [item], "create");
    if (this.ids.length !== 1) return item;
    const id = this.idValue(item);
    if (!assigned(id ?? null)) return item;
    return (await this.readSingleById(id!)) ?? item;
  };

  private updateCore = async (item: T, byWhere?: IWhere, options?: CRUDWriteOptions): Promise<Response> => {
    const response = await this.save(item, byWhere);
    if (this.requireOne(options)) this.ensureOneRow("Update", response);
    if (this.enriched) await this.write.persist(this.tree, [item], "update");
    return response;
  };

  private deleteCore = async (item: T, byWhere?: IWhere, options?: CRUDWriteOptions): Promise<Response> => {
    if (this.enriched) await this.write.persist(this.tree, [item], "delete");
    const response = await this.remove(item, byWhere);
    if (this.requireOne(options)) this.ensureOneRow("Delete", response);
    return response;
  };

  readSingleById = async (id: Scalar | Cells): Promise<T | undefined> =>
    this.readSingle(this.byId(id));

  private insert = async (item: T): Promise<Response> => {
    const record = await lookupRow(
      this.write,
      this.tree,
      item,
      this.schema,
      this.column,
      this.objectConverter!,
      this.rowConverter,
    );
    const extras = this.writeSources();
    const fields = fieldsOf(
      record,
      (col) =>
        extras.has(col)
        || (listed(this.createProperties, col, true)
          && (!this.ids.includes(col) || assigned(record[col] ?? null))),
      extras,
      this.cell,
      this.destinationOf,
      this.crudStatements.readColumns,
      this.column,
    );
    distinctColumns(fields, this.column);
    const column = this.ids[0];
    const needsId = this.ids.length === 1 && column !== undefined && !fields.some((field) => field.name === column);
    const inserted = this.crudStatements.insert(fields);
    const statement = needsId
      ? new InsertStatement(inserted.table, inserted.fields, this.crudStatements.selectInsertedId(column).column)
      : inserted;
    const response = await execute(this.command(), statement, statement.fields);
    if (needsId) this.writeInsertedId(item, { [column]: response.result });
    return response;
  };

  private writeInsertedId = (target: T, row: Cells): void => {
    const column = this.ids[0]!;
    const cells = this.rowConverter ? this.rowConverter.convert(row) : row;
    const converted =
      this.objectConverter instanceof MetaDataRowTypeConverter
        ? this.objectConverter.convert(cells, this.type)
        : this.objectConverter!.convert(cells);
    const value = scalarOf((converted as Props)[column]);
    if (value !== undefined) (target as Props)[column] = value;
  };

  private idValue = (item: T): Scalar | undefined => scalarOf((item as Props)[this.ids[0]!]);

  private save = async (item: T, byWhere?: IWhere): Promise<Response> => {
    const record = await lookupRow(
      this.write,
      this.tree,
      item,
      this.schema,
      this.column,
      this.objectConverter!,
      this.rowConverter,
    );
    const extras = this.writeSources();
    const fields = fieldsOf(
      record,
      (col) => extras.has(col) || listed(this.updateProperties, col, !this.ids.includes(col)),
      extras,
      this.cell,
      this.destinationOf,
      this.crudStatements.readColumns,
      this.column,
      false,
    );
    distinctColumns(fields, this.column);
    if (fields.length === 0) throw new DatasourceError("Update requires at least one non-Id field");
    const statement = this.crudStatements.update(
      fields,
      byWhere ?? this.idWhere(record),
      (name, value) => this.cell(name, value, byWhere === undefined),
    );
    return execute(this.command(), statement, statement.parameters);
  };

  private remove = async (item: T, byWhere?: IWhere): Promise<Response> => {
    const record = this.reverseConvert(item);
    const statement = this.crudStatements.delete(
      byWhere ?? this.idWhere(record),
      (name, value) => this.cell(name, value, byWhere === undefined),
    );
    const listed = statement.where?.parameters ?? [];
    const parameters = listed.length
      ? listed
      : DefaultStatementTextRenderer.instance.render(statement).includes("$")
        ? fieldsOf(record, () => true, new Set(), this.cell, this.destinationOf, this.crudStatements.readColumns, this.column)
        : [];
    return execute(this.command(), statement, parameters);
  };

  private byId = (id: Scalar | Cells): IWhere => {
    if (this.ids.length === 0) throw new DatasourceError("ReadSingleById requires an Id column");
    if (isCells(id)) return this.idWhere(id);
    if (this.ids.length !== 1)
      throw new DatasourceError("Composite id requires a row keyed by each Id column");
    return this.idWhere({ [this.ids[0]!]: id });
  };

  private reverseConvert = (item: T): Cells => {
    const record = this.objectConverter!.reverseConvert(item);
    return this.rowConverter ? this.rowConverter.reverseConvert(record) : record;
  };

  private idWhere = (record: Cells): IWhere => {
    const parts: IExpression[] = this.ids.map((col) => {
      if (!Object.prototype.hasOwnProperty.call(record, col))
        throw new DatasourceError(`Missing Id value "${col}"`);
      return new Operator.Equals(col, record[col] as Scalar);
    });
    return new Where(
      parts.length === 0
        ? new Operator.Equals(new Literal(1), new Literal(1))
        : parts.reduce((left, right) => new Operator.And(left, right)),
    );
  };

  writeSources = (): Set<string> => this.write.sources?.(this.tree, this.column) ?? new Set();

  private destinationOf = (name: string): boolean => this.write.destination?.(this.tree, name) ?? false;
}

const lastEnrichment = <T, TRelated = T, TLink = TRelated>(host: object): StoredEnrichment<T, TRelated, TLink> =>
  asRelated(enrichmentsOf<T>(host)!.at(-1)!);
