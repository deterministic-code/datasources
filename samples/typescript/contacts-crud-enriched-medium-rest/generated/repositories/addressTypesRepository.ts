import { AddressType } from "../types/datasource/addressType";
import { CRUDRepositoryBuilder, DictionaryMapper, ReadonlyRepository, Schema, ExpressionEvaluator, Where, type IConnection, type IExecuteStoredProcedureStatement, type ISelectStatement, type IWhere, type Parameter, type ReadonlyRepositoryMappingOptions } from "@deterministic-code/datasources";
const readonlyOptions = (connection: IConnection) =>
  new CRUDRepositoryBuilder<AddressType>()
    .add({ type: AddressType, entity: "AddressType", entityMapper: new DictionaryMapper([["AddressType", "address_types"]]), propertyMappings: new DictionaryMapper([]), readProperties: ["id", "uuid", "created", "updated", "version", "name", "description"], schema: new Schema({ id: { type: "integer", nullable: false, hasDefault: false, isId: true }, uuid: { type: "uuid", nullable: false, hasDefault: true }, created: { type: "datetime", nullable: false, hasDefault: true }, updated: { type: "datetime", nullable: false, hasDefault: true }, version: { type: "binary", nullable: false, hasDefault: true }, name: { type: "string", nullable: false, hasDefault: false }, description: { type: "string", nullable: true, hasDefault: false } }) })
    .add("sqlite", { type: AddressType, entity: "AddressType", entityMapper: new DictionaryMapper([["AddressType", "address_types"]]), propertyMappings: new DictionaryMapper([]), readProperties: ["id", "uuid", "created", "updated", "version", "name", "description"], schema: new Schema({ id: { type: "integer", nullable: false, hasDefault: false, isId: true }, uuid: { type: "uuid", nullable: false, hasDefault: true }, created: { type: "datetime", nullable: false, hasDefault: true }, updated: { type: "datetime", nullable: false, hasDefault: true }, version: { type: "binary", nullable: false, hasDefault: true }, name: { type: "string", nullable: false, hasDefault: false }, description: { type: "string", nullable: true, hasDefault: false } }) })
    .add("mysql", { type: AddressType, entity: "AddressType", entityMapper: new DictionaryMapper([["AddressType", "address_types"]]), propertyMappings: new DictionaryMapper([]), readProperties: ["id", "uuid", "created", "updated", "version", "name", "description"], schema: new Schema({ id: { type: "integer", nullable: false, hasDefault: false, isId: true }, uuid: { type: "uuid", nullable: false, hasDefault: true }, created: { type: "datetime", nullable: false, hasDefault: true }, updated: { type: "datetime", nullable: false, hasDefault: true }, version: { type: "binary", nullable: false, hasDefault: true }, name: { type: "string", nullable: false, hasDefault: false }, description: { type: "string", nullable: true, hasDefault: false } }) })
    .add("postgres", { type: AddressType, entity: "AddressType", entityMapper: new DictionaryMapper([["AddressType", "address_types"]]), propertyMappings: new DictionaryMapper([]), readProperties: ["id", "uuid", "created", "updated", "version", "name", "description"], schema: new Schema({ id: { type: "integer", nullable: false, hasDefault: false, isId: true }, uuid: { type: "uuid", nullable: false, hasDefault: true }, created: { type: "datetime", nullable: false, hasDefault: true }, updated: { type: "datetime", nullable: false, hasDefault: true }, version: { type: "binary", nullable: false, hasDefault: true }, name: { type: "string", nullable: false, hasDefault: false }, description: { type: "string", nullable: true, hasDefault: false } }) })
    .for(connection);

export class AddressTypesRepository extends ReadonlyRepository<AddressType> {
  constructor(connection: IConnection) {
    super(connection, readonlyOptions(connection));
  }
  private static readonly cached: AddressType[] = [
    Object.assign(new AddressType(), { id: 1, uuid: "1e75343a-f291-5115-a555-47c1f64a2c69", name: "Home" }),
    Object.assign(new AddressType(), { id: 2, uuid: "17222ad6-7a4a-547c-b7c7-083cf9664323", name: "Work" }),
  ];

  private cacheMatches(
    query: ISelectStatement | IWhere | IExecuteStoredProcedureStatement | undefined,
    item: AddressType,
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
    options?: ReadonlyRepositoryMappingOptions<AddressType>,
  ): AsyncIterable<AddressType> {
    for (const item of AddressTypesRepository.cached)
      if (this.cacheMatches(query, item)) yield item;
  }

  override async readSingle(
    query?: ISelectStatement | IWhere | IExecuteStoredProcedureStatement,
    parameters?: Parameter[],
    options?: ReadonlyRepositoryMappingOptions<AddressType>,
  ): Promise<AddressType | undefined> {
    for await (const item of this.read(query, parameters, options)) return item;
    return undefined;
  }
  static createReadonly = (connection: IConnection) => new AddressTypesRepository(connection);
}
