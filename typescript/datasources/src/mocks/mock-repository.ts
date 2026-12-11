import type { Scalar } from "../builders/Scalar.ts";
import type { Cells } from "../converters/Value.ts";
import type { Constructable } from "../converters/Constructable.ts";
import type { IConnection } from "../IConnection.ts";
import type { Parameter } from "../Parameter.ts";
import type { IExecuteStoredProcedureStatement } from "../statements/IExecuteStoredProcedureStatement.ts";
import type { ISelectStatement } from "../statements/ISelectStatement.ts";
import type { ICRUDRepository } from "../ICRUDRepository.ts";
import { ReadonlyRepository, untyped } from "../ReadonlyRepository.ts";
import type { ReadonlyRepositoryMappingOptions } from "../ReadonlyRepositoryMappingOptions.ts";
import type { Response } from "../Response.ts";
import type { IWhere } from "../statements/IWhere.ts";
import type { CRUDWriteOptions } from "../CRUDWriteOptions.ts";

export class MockRepository<T = Cells> extends ReadonlyRepository<T> implements ICRUDRepository<T> {
  readonly ids: readonly string[] = [];
  items: T[] = [];
  readSingleCalls: Array<ISelectStatement | IWhere | IExecuteStoredProcedureStatement | undefined> = [];
  readCalls: Array<ISelectStatement | IWhere | IExecuteStoredProcedureStatement | undefined> = [];
  addCalls: T[] = [];
  updateCalls: Array<{ item: T; byWhere?: IWhere }> = [];
  deleteCalls: Array<{ item: T; byWhere?: IWhere }> = [];
  readSingleError?: unknown;
  readError?: unknown;
  addError?: unknown;
  updateError?: unknown;
  deleteError?: unknown;
  addResponse: Response = { result: null, rowsAffected: 1 };
  updateResponse: Response = { result: null, rowsAffected: 1 };
  deleteResponse: Response = { result: null, rowsAffected: 1 };

  constructor(
    _connection: IConnection,
    type: Constructable<T> = untyped<T>(),
  ) {
    super(type);
  }

  async readSingle(
    query?: ISelectStatement | IWhere | IExecuteStoredProcedureStatement,
    _parameters?: Parameter[],
    _options?: ReadonlyRepositoryMappingOptions<T>,
  ): Promise<T | undefined> {
    this.readSingleCalls.push(query);
    if (this.readSingleError) {
      throw this.readSingleError;
    }
    return this.items[0];
  }

  async *read(
    query?: ISelectStatement | IWhere | IExecuteStoredProcedureStatement,
    _parameters?: Parameter[],
    _options?: ReadonlyRepositoryMappingOptions<T>,
  ): AsyncIterable<T> {
    this.readCalls.push(query);
    if (this.readError) {
      throw this.readError;
    }
    for (const item of this.items) {
      yield item;
    }
  }

  async create(item: T): Promise<T> {
    this.addCalls.push(item);
    if (this.addError) {
      throw this.addError;
    }
    this.items.push(item);
    this.addResponse = { result: item, rowsAffected: 1 };
    return item;
  }

  async update(item: T, byWhere?: IWhere, options?: CRUDWriteOptions): Promise<Response> {
    this.updateCalls.push({ item, byWhere });
    if (this.updateError) {
      throw this.updateError;
    }
    void options;
    return this.updateResponse;
  }

  async delete(item: T, byWhere?: IWhere, options?: CRUDWriteOptions): Promise<Response> {
    this.deleteCalls.push({ item, byWhere });
    if (this.deleteError) {
      throw this.deleteError;
    }
    void options;
    return this.deleteResponse;
  }

  readSingleById = (_id: Scalar | Cells): Promise<T | undefined> => this.readSingle();
}
