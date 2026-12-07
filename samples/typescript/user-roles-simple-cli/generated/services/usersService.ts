import { UserBase } from "../types/datasource/userBase";
import { UserBaseCreate } from "../types/view/userBaseCreate";
import {
  Aggregate,
  DeleteStatement,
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

export class UsersService {
  constructor(private readonly repository: ICRUDRepository<UserBase>) {}
  async create(input: UserBaseCreate): Promise<UserBase> {
    const item = new UserBase();
    item.username = input.username;
    item.password = input.password;
    item.isEnabled = input.isEnabled;
    return this.repository.create(item);
  }
  async getByUsername(username: string): Promise<UserBase[]> {
    const query = new SelectStatement({ table: "UserBase", fields: ["id", "uuid", "created", "updated", "username", "password", "isEnabled"], where: new Where("username", eq, username) });
    const rows: UserBase[] = [];
    for await (const row of this.repository.read(query)) rows.push(row);
    return rows;
  }
  async getSingleByUuid(uuid: string): Promise<UserBase | undefined> {
    const query = new SelectStatement({ table: "UserBase", fields: ["id", "uuid", "created", "updated", "username", "password", "isEnabled"], where: new Where("uuid", eq, uuid), limit: 1 });
    return this.repository.readSingle(query);
  }
  async getByIsEnabled(isEnabled: boolean): Promise<UserBase[]> {
    const query = new SelectStatement({ table: "UserBase", fields: ["id", "uuid", "created", "updated", "username", "password", "isEnabled"], where: new Where("isEnabled", eq, isEnabled) });
    const rows: UserBase[] = [];
    for await (const row of this.repository.read(query)) rows.push(row);
    return rows;
  }
  async getByGreaterThanId(id: number): Promise<UserBase[]> {
    const query = new SelectStatement({ table: "UserBase", fields: ["id", "uuid", "created", "updated", "username", "password", "isEnabled"], where: new Where("id", gt, id) });
    const rows: UserBase[] = [];
    for await (const row of this.repository.read(query)) rows.push(row);
    return rows;
  }
  async getUsernameById(id: number): Promise<string[]> {
    const query = new SelectStatement({ table: "UserBase", fields: ["username"], where: new Where("id", eq, id) });
    const rows: Array<string> = [];
    for await (const row of this.repository.read(query)) rows.push(row.username);
    return rows;
  }
  async getCountByGreaterThanId(id: number): Promise<number> {
    const query = new SelectStatement({ table: "UserBase", fields: [Aggregate.count("*")], where: new Where("id", gt, id), limit: 1 });
    for await (const row of this.repository.read(query)) { void row; }
    return 0 as never;
  }
  async updateBy(item: UserBase): Promise<Response> {
    return this.repository.update(item);
  }
  async deleteByUsername(username: string): Promise<Response> {
    const statement = new DeleteStatement("UserBase", new Where("username", eq, username));
    const item = {} as UserBase;
    return this.repository.delete(item, statement.where);
  }
}
