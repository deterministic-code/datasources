import { Node } from "../types/datasource/node";
import { NodeCreate } from "../types/view/nodeCreate";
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

export class NodesService {
  constructor(private readonly repository: ICRUDRepository<Node>) {}
  async create(input: NodeCreate): Promise<Node> {
    const item = new Node();
    item.value = input.value;
    return this.repository.create(item);
  }
  async getByValue(value: string): Promise<Node[]> {
    const query = new SelectStatement({ table: "Node", fields: ["id", "value"], where: new Where("value", eq, value) });
    const rows: Node[] = [];
    for await (const row of this.repository.read(query)) rows.push(row);
    return rows;
  }
  async getByGreaterThanId(id: number): Promise<Node[]> {
    const query = new SelectStatement({ table: "Node", fields: ["id", "value"], where: new Where("id", gt, id) });
    const rows: Node[] = [];
    for await (const row of this.repository.read(query)) rows.push(row);
    return rows;
  }
  async getValueById(id: number): Promise<string[]> {
    const query = new SelectStatement({ table: "Node", fields: ["value"], where: new Where("id", eq, id) });
    const rows: Array<string> = [];
    for await (const row of this.repository.read(query)) rows.push(row.value);
    return rows;
  }
  async getCountByGreaterThanId(id: number): Promise<number> {
    const query = new SelectStatement({ table: "Node", fields: [Aggregate.count("*")], where: new Where("id", gt, id), limit: 1 });
    for await (const row of this.repository.read(query)) { void row; }
    return 0 as never;
  }
  async updateBy(item: Node): Promise<Response> {
    return this.repository.update(item);
  }
  async deleteByValue(value: string): Promise<Response> {
    const statement = new DeleteStatement("Node", new Where("value", eq, value));
    const item = {} as Node;
    return this.repository.delete(item, statement.where);
  }
}
