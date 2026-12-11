import { ContactSource } from "../types/datasource/contactSource";
import { CRUDRepositoryBuilder, DictionaryMapper, ReadonlyRepository, Schema, ExpressionEvaluator, Where, type IConnection, type IExecuteStoredProcedureStatement, type ISelectStatement, type IWhere, type Parameter, type ReadonlyRepositoryMappingOptions } from "@deterministic-code/datasources";
const readonlyOptions = (connection: IConnection) =>
  new CRUDRepositoryBuilder<ContactSource>()
    .add({ type: ContactSource, entity: "ContactSource", entityMapper: new DictionaryMapper([["ContactSource", "contact_sources"]]), propertyMappings: new DictionaryMapper([]), readProperties: ["id", "uuid", "created", "updated", "version", "name", "description"], schema: new Schema({ id: { type: "integer", nullable: false, hasDefault: false, isId: true }, uuid: { type: "uuid", nullable: false, hasDefault: true }, created: { type: "datetime", nullable: false, hasDefault: true }, updated: { type: "datetime", nullable: false, hasDefault: true }, version: { type: "binary", nullable: false, hasDefault: true }, name: { type: "string", nullable: false, hasDefault: false }, description: { type: "string", nullable: true, hasDefault: false } }) })
    .add("sqlite", { type: ContactSource, entity: "ContactSource", entityMapper: new DictionaryMapper([["ContactSource", "contact_sources"]]), propertyMappings: new DictionaryMapper([]), readProperties: ["id", "uuid", "created", "updated", "version", "name", "description"], schema: new Schema({ id: { type: "integer", nullable: false, hasDefault: false, isId: true }, uuid: { type: "uuid", nullable: false, hasDefault: true }, created: { type: "datetime", nullable: false, hasDefault: true }, updated: { type: "datetime", nullable: false, hasDefault: true }, version: { type: "binary", nullable: false, hasDefault: true }, name: { type: "string", nullable: false, hasDefault: false }, description: { type: "string", nullable: true, hasDefault: false } }) })
    .add("mysql", { type: ContactSource, entity: "ContactSource", entityMapper: new DictionaryMapper([["ContactSource", "contact_sources"]]), propertyMappings: new DictionaryMapper([]), readProperties: ["id", "uuid", "created", "updated", "version", "name", "description"], schema: new Schema({ id: { type: "integer", nullable: false, hasDefault: false, isId: true }, uuid: { type: "uuid", nullable: false, hasDefault: true }, created: { type: "datetime", nullable: false, hasDefault: true }, updated: { type: "datetime", nullable: false, hasDefault: true }, version: { type: "binary", nullable: false, hasDefault: true }, name: { type: "string", nullable: false, hasDefault: false }, description: { type: "string", nullable: true, hasDefault: false } }) })
    .add("postgres", { type: ContactSource, entity: "ContactSource", entityMapper: new DictionaryMapper([["ContactSource", "contact_sources"]]), propertyMappings: new DictionaryMapper([]), readProperties: ["id", "uuid", "created", "updated", "version", "name", "description"], schema: new Schema({ id: { type: "integer", nullable: false, hasDefault: false, isId: true }, uuid: { type: "uuid", nullable: false, hasDefault: true }, created: { type: "datetime", nullable: false, hasDefault: true }, updated: { type: "datetime", nullable: false, hasDefault: true }, version: { type: "binary", nullable: false, hasDefault: true }, name: { type: "string", nullable: false, hasDefault: false }, description: { type: "string", nullable: true, hasDefault: false } }) })
    .for(connection);

export class ContactSourcesRepository extends ReadonlyRepository<ContactSource> {
  constructor(connection: IConnection) {
    super(connection, readonlyOptions(connection));
  }
  private static readonly cached: ContactSource[] = [
    Object.assign(new ContactSource(), { id: 1, uuid: "1d3e841c-6a99-5e61-8283-879f22e8d932", name: "Manual" }),
    Object.assign(new ContactSource(), { id: 2, uuid: "38dd404e-9605-5681-a425-678204a8ae48", name: "Imported", description: "Loaded from a CSV or vCard import." }),
    Object.assign(new ContactSource(), { id: 3, uuid: "ef86312e-ba98-502a-90c7-96af9357a65b", name: "OAuth", description: "Synced from a third-party provider." }),
  ];

  private cacheMatches(
    query: ISelectStatement | IWhere | IExecuteStoredProcedureStatement | undefined,
    item: ContactSource,
  ): boolean {
    if (query === undefined || !(query instanceof Where)) return true;
    return new ExpressionEvaluator().evaluate(query, {
      id: item.id,
      uuid: item.uuid,
      name: item.name,
      description: item.description,
    }) === true;
  }

  override async *read(
    query?: ISelectStatement | IWhere | IExecuteStoredProcedureStatement,
    parameters?: Parameter[],
    options?: ReadonlyRepositoryMappingOptions<ContactSource>,
  ): AsyncIterable<ContactSource> {
    for (const item of ContactSourcesRepository.cached)
      if (this.cacheMatches(query, item)) yield item;
  }

  override async readSingle(
    query?: ISelectStatement | IWhere | IExecuteStoredProcedureStatement,
    parameters?: Parameter[],
    options?: ReadonlyRepositoryMappingOptions<ContactSource>,
  ): Promise<ContactSource | undefined> {
    for await (const item of this.read(query, parameters, options)) return item;
    return undefined;
  }
  static createReadonly = (connection: IConnection) => new ContactSourcesRepository(connection);
}
