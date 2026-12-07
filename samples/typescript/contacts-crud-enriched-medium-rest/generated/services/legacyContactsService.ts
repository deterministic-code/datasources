import { LegacyContact } from "../types/view/legacyContact";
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

export class LegacyContactsService {
  constructor(private readonly repository: ICRUDRepository<LegacyContact>) {}
  async getByEmail(email: string): Promise<LegacyContact[]> {
    const query = new SelectStatement({ table: "LegacyContact", fields: ["key", "firstName", "lastName", "email", "importedAt"], where: new Where("email", eq, email) });
    const rows: LegacyContact[] = [];
    for await (const row of this.repository.read(query)) rows.push(row);
    return rows;
  }
  async getByFirstNameAndLastName(firstName: string, lastName: string): Promise<LegacyContact[]> {
    const query = new SelectStatement({ table: "LegacyContact", fields: ["key", "firstName", "lastName", "email", "importedAt"], where: new Where("firstName", eq, firstName).and("lastName", eq, lastName) });
    const rows: LegacyContact[] = [];
    for await (const row of this.repository.read(query)) rows.push(row);
    return rows;
  }
  async updateSetFirstNameByEmail(firstName: string, email: string): Promise<Response> {
    const statement = new UpdateStatement("LegacyContact", [{ name: "firstName", value: firstName }], new Where("email", eq, email));
    const item = (await this.repository.readSingle(statement.where)) ?? new LegacyContact();
    item.firstName = firstName;
    return this.repository.update(item, statement.where);
  }
  async deleteByEmail(email: string): Promise<Response> {
    const statement = new DeleteStatement("LegacyContact", new Where("email", eq, email));
    const item = {} as LegacyContact;
    return this.repository.delete(item, statement.where);
  }
}
