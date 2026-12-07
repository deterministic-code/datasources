import { Role } from "../types/datasource/role";
import { RoleCreate } from "../types/view/roleCreate";
import {
  Aggregate,
  DeleteStatement,
  DatasourceError,
  eq,
  ge,
  gt,
  le,
  lt,
  ne,
  ExecuteStoredProcedureStatement,
  OrderBy,
  SelectStatement,
  UpdateStatement,
  Response,
  Where,
  type ICRUDRepository,
} from "@deterministic-code/datasources";

export class RolesService {
  constructor(private readonly repository: ICRUDRepository<Role>) {}
  async create(input: RoleCreate): Promise<Role> {
    const item = new Role();
    item.name = input.name;
    item.description = input.description;
    item.isEnabled = input.isEnabled;
    return this.repository.create(item);
  }
  async getByName(name: string): Promise<Role[]> {
    const query = new SelectStatement({ table: "Role", fields: ["id", "uuid", "created", "updated", "version", "name", "description", "isEnabled"], where: new Where("name", eq, name) });
    const rows: Role[] = [];
    for await (const row of this.repository.read(query)) rows.push(row);
    return rows;
  }
  async getSingleByUuid(uuid: string): Promise<Role | undefined> {
    const query = new SelectStatement({ table: "Role", fields: ["id", "uuid", "created", "updated", "version", "name", "description", "isEnabled"], where: new Where("uuid", eq, uuid), limit: 1 });
    return this.repository.readSingle(query);
  }
  async getByIsEnabled(isEnabled: boolean): Promise<Role[]> {
    const query = new SelectStatement({ table: "Role", fields: ["id", "uuid", "created", "updated", "version", "name", "description", "isEnabled"], where: new Where("isEnabled", eq, isEnabled) });
    const rows: Role[] = [];
    for await (const row of this.repository.read(query)) rows.push(row);
    return rows;
  }
  async getByGreaterThanId(id: number): Promise<Role[]> {
    const query = new SelectStatement({ table: "Role", fields: ["id", "uuid", "created", "updated", "version", "name", "description", "isEnabled"], where: new Where("id", gt, id) });
    const rows: Role[] = [];
    for await (const row of this.repository.read(query)) rows.push(row);
    return rows;
  }
  async getNameById(id: number): Promise<string[]> {
    const query = new SelectStatement({ table: "Role", fields: ["name"], where: new Where("id", eq, id) });
    const rows: Array<string> = [];
    for await (const row of this.repository.read(query)) rows.push(row.name);
    return rows;
  }
  async getCountByGreaterThanId(id: number): Promise<number> {
    const query = new SelectStatement({ table: "Role", fields: [Aggregate.count("*")], where: new Where("id", gt, id), limit: 1 });
    for await (const row of this.repository.read(query)) { void row; }
    return 0 as never;
  }
  async updateBy(item: Role): Promise<Response> {
    const expected = item.version;
    const response = await this.repository.update(item, new Where("id", eq, item.id).and("version", eq, expected));
    if (response.rowsAffected !== 1) throw new DatasourceError(`Update affected ${response.rowsAffected} rows`);
    return response;
  }
  async deleteByName(name: string): Promise<Response> {
    const statement = new DeleteStatement("Role", new Where("name", eq, name));
    const item = {} as Role;
    return this.repository.delete(item, statement.where);
  }
}
