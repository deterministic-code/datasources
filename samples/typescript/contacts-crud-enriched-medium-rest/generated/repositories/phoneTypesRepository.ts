import { PhoneType } from "../types/datasource/phoneType";
import { CRUDRepositoryBuilder, DictionaryMapper, ReadonlyRepository, Schema, ExpressionEvaluator, Where, type IConnection, type IExecuteStoredProcedureStatement, type ISelectStatement, type IWhere, type Parameter, type ReadonlyRepositoryMappingOptions } from "@deterministic-code/datasources";
const readonlyOptions = (connection: IConnection) =>
  new CRUDRepositoryBuilder<PhoneType>()
    .add({ type: PhoneType, entity: "PhoneType", entityMapper: new DictionaryMapper([["PhoneType", "phone_types"]]), propertyMappings: new DictionaryMapper([]), readProperties: ["id", "uuid", "created", "updated", "version", "name", "description"], schema: new Schema({ id: { type: "integer", nullable: false, hasDefault: false, isId: true }, uuid: { type: "uuid", nullable: false, hasDefault: true }, created: { type: "datetime", nullable: false, hasDefault: true }, updated: { type: "datetime", nullable: false, hasDefault: true }, version: { type: "binary", nullable: false, hasDefault: true }, name: { type: "string", nullable: false, hasDefault: false }, description: { type: "string", nullable: true, hasDefault: false } }) })
    .add("sqlite", { type: PhoneType, entity: "PhoneType", entityMapper: new DictionaryMapper([["PhoneType", "phone_types"]]), propertyMappings: new DictionaryMapper([]), readProperties: ["id", "uuid", "created", "updated", "version", "name", "description"], schema: new Schema({ id: { type: "integer", nullable: false, hasDefault: false, isId: true }, uuid: { type: "uuid", nullable: false, hasDefault: true }, created: { type: "datetime", nullable: false, hasDefault: true }, updated: { type: "datetime", nullable: false, hasDefault: true }, version: { type: "binary", nullable: false, hasDefault: true }, name: { type: "string", nullable: false, hasDefault: false }, description: { type: "string", nullable: true, hasDefault: false } }) })
    .add("mysql", { type: PhoneType, entity: "PhoneType", entityMapper: new DictionaryMapper([["PhoneType", "phone_types"]]), propertyMappings: new DictionaryMapper([]), readProperties: ["id", "uuid", "created", "updated", "version", "name", "description"], schema: new Schema({ id: { type: "integer", nullable: false, hasDefault: false, isId: true }, uuid: { type: "uuid", nullable: false, hasDefault: true }, created: { type: "datetime", nullable: false, hasDefault: true }, updated: { type: "datetime", nullable: false, hasDefault: true }, version: { type: "binary", nullable: false, hasDefault: true }, name: { type: "string", nullable: false, hasDefault: false }, description: { type: "string", nullable: true, hasDefault: false } }) })
    .add("postgres", { type: PhoneType, entity: "PhoneType", entityMapper: new DictionaryMapper([["PhoneType", "phone_types"]]), propertyMappings: new DictionaryMapper([]), readProperties: ["id", "uuid", "created", "updated", "version", "name", "description"], schema: new Schema({ id: { type: "integer", nullable: false, hasDefault: false, isId: true }, uuid: { type: "uuid", nullable: false, hasDefault: true }, created: { type: "datetime", nullable: false, hasDefault: true }, updated: { type: "datetime", nullable: false, hasDefault: true }, version: { type: "binary", nullable: false, hasDefault: true }, name: { type: "string", nullable: false, hasDefault: false }, description: { type: "string", nullable: true, hasDefault: false } }) })
    .for(connection);

export class PhoneTypesRepository extends ReadonlyRepository<PhoneType> {
  constructor(connection: IConnection) {
    super(connection, readonlyOptions(connection));
  }
  private static readonly cached: PhoneType[] = [
    Object.assign(new PhoneType(), { id: 1, uuid: "775f24d4-e8cb-505c-9671-1d53c44f2780", name: "Mobile" }),
  ];

  private cacheMatches(
    query: ISelectStatement | IWhere | IExecuteStoredProcedureStatement | undefined,
    item: PhoneType,
  ): boolean {
    if (query === undefined || !(query instanceof Where)) return true;
    return new ExpressionEvaluator().evaluate(query, {
      id: item.id,
      uuid: item.uuid,
      name: item.name,
    }) === true;
  }

  override async *read(
    query?: ISelectStatement | IWhere | IExecuteStoredProcedureStatement,
    parameters?: Parameter[],
    options?: ReadonlyRepositoryMappingOptions<PhoneType>,
  ): AsyncIterable<PhoneType> {
    for (const item of PhoneTypesRepository.cached)
      if (this.cacheMatches(query, item)) yield item;
  }

  override async readSingle(
    query?: ISelectStatement | IWhere | IExecuteStoredProcedureStatement,
    parameters?: Parameter[],
    options?: ReadonlyRepositoryMappingOptions<PhoneType>,
  ): Promise<PhoneType | undefined> {
    for await (const item of this.read(query, parameters, options)) return item;
    return undefined;
  }
  static createReadonly = (connection: IConnection) => new PhoneTypesRepository(connection);
}
