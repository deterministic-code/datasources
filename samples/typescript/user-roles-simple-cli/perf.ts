import { BatchCommandIBulkWriteStrategy, BulkCRUDRepository, CreateBulkCreateStoredProcedureStatement, CreateBulkDeleteStoredProcedureStatement, CreateBulkUpdateStoredProcedureStatement, CreateTableStatement, DatasourceFactory, Native, PrimaryKey, StoredProcedureBulkWriteStrategy, type Column, type IBulkWriteStrategy, type IConnection, type RoutineParameter } from "@deterministic-code/datasources";
import { MysqlDriver } from "@deterministic-code/datasources-mysql";
import { PostgresDriver } from "@deterministic-code/datasources-postgres";
import { SqliteDriver } from "@deterministic-code/datasources-sqlite";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { users as seedUsers } from "../../../scripts/perf-data.mjs";

type SeedUser = {
  id: number;
  username: string;
  password: string;
  is_enabled: boolean;
  created: string;
  updated: number[];
};

class User {
  id = 0;
  username = "";
  password = "";
  is_enabled = true;
  created = new Date();
  updated = new Uint8Array([1, 2, 3]);
}

const sample = dirname(fileURLToPath(import.meta.url));
const provider = process.env.PROVIDER ?? "sqlite";
const strategyName = process.env.PERF_STRATEGY ?? "batch";
const rows = Number(process.env.PERF_ROWS ?? 1000);
const chunk = Number(process.env.PERF_CHUNK ?? 500);
const url = process.env.DATASOURCE_URL ?? `sqlite:///${resolve(sample, "perf.sqlite")}`;

const batched = strategyName === "batch" || (strategyName === "procedure" && provider === "sqlite");

const strategy = (): IBulkWriteStrategy<User> | undefined => {
  if (strategyName === "single") return undefined;
  if (batched) return new BatchCommandIBulkWriteStrategy<User>();
  if (strategyName === "procedure")
    return new StoredProcedureBulkWriteStrategy<User>("bulk_create_user", "bulk_update_user", "bulk_delete_user");
  throw new Error(strategyName);
};

const each = async <T>(items: T[], write: (batch: T[]) => Promise<unknown>) => {
  if (!batched) return write(items);
  for (let at = 0; at < items.length; at += chunk) await write(items.slice(at, at + chunk));
};

const column = (name: string, type: string, identity = false): Column => ({ name, type, identity });

const schema = async (connection: IConnection) => {
  const command = connection.createCommand();
  if (command.executeStatement === undefined) throw new Error("schema");
  await command.executeStatement(new CreateTableStatement("users", [
    column("id", "int", true),
    column("username", "string"),
    column("password", "string"),
    column("is_enabled", "bool"),
    column("created", "datetime"),
    column("updated", "binary"),
  ], [new PrimaryKey("users_pk", ["id"])]));
};

const field = (name: string, type: string): RoutineParameter => ({ name, type });

const bulk = async (
  connection: IConnection,
  stem: string,
  table: string,
  create: RoutineParameter[],
  update: RoutineParameter[],
  key: string,
  keyType: string,
  returnsIds = true,
  match: readonly string[] = [],
) => {
  const command = connection.createCommand();
  if (command.executeStatement === undefined) throw new Error("procedures");
  const payload = field("payload", "payload");
  const keys = match.length > 0 ? match : [key];
  const remove = keys.map((name) => {
    const column = update.find((item) => item.name === name);
    if (column === undefined) throw new Error(name);
    return column;
  });
  await command.executeStatement(new CreateBulkCreateStoredProcedureStatement(`bulk_create_${stem}`, table, create, payload, key, keyType, returnsIds));
  await command.executeStatement(new CreateBulkUpdateStoredProcedureStatement(`bulk_update_${stem}`, table, update, payload, key, keyType, match));
  await command.executeStatement(new CreateBulkDeleteStoredProcedureStatement(`bulk_delete_${stem}`, table, remove, payload, key, keyType, match));
};

const procedures = (connection: IConnection) => {
  const columns = [
    field("username", "string"),
    field("password", "string"),
    field("is_enabled", "bool"),
    field("created", "datetime"),
    field("updated", "binary"),
  ];
  return bulk(connection, "user", "users", columns, [field("id", "int"), ...columns], "id", "int");
};

const count = async (connection: IConnection, table: string) => {
  const reader = await connection.createCommand().executeReaderNative(new Native(`SELECT COUNT(*) AS n FROM ${table}`));
  await reader.next();
  const n = reader.current?.n;
  return typeof n === "number" ? n : Number(n);
};

DatasourceFactory.register("sqlite", new SqliteDriver());
DatasourceFactory.register("mysql", new MysqlDriver());
DatasourceFactory.register("postgres", new PostgresDriver());
const ds = DatasourceFactory.create({ PROVIDER: provider, DATASOURCE_URL: url });
const connection = await ds.createConnection();
await connection.open();
try {
  await schema(connection);
  if (strategyName === "procedure" && provider !== "sqlite") await procedures(connection);
  const usersRepo = new BulkCRUDRepository(connection, { type: User, entity: "users" }, strategy());
  const seed = (process.env.PERF_DATA
    ? JSON.parse(readFileSync(process.env.PERF_DATA, "utf8"))
    : seedUsers(rows)) as SeedUser[];
  const users = seed.map((row) =>
    Object.assign(new User(), {
      ...row,
      created: new Date(row.created),
      updated: Uint8Array.from(row.updated),
    }),
  );
  const createStarted = performance.now();
  await each(users, (batch) => usersRepo.createBulk(batch));
  const createMs = performance.now() - createStarted;
  if ((await count(connection, "users")) !== users.length) throw new Error("create count");
  for (const user of users) user.is_enabled = false;
  const updateStarted = performance.now();
  await each(users, (batch) => usersRepo.updateBulk(batch));
  const updateMs = performance.now() - updateStarted;
  process.stdout.write(
    `${JSON.stringify({
      sample: "user-roles-simple-cli",
      language: "typescript",
      provider,
      strategy: strategyName,
      rows: users.length,
      chunk: batched ? Math.min(chunk, users.length) : users.length,
      createMs,
      updateMs,
      createPerSec: users.length / (createMs / 1000),
      updatePerSec: users.length / (updateMs / 1000),
      counts: { users: users.length },
    })}\n`,
  );
} finally {
  await connection.close().catch(() => undefined);
}
