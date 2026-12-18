import {
  AlterTableStatement,
  BulkDeleteStatement,
  BulkInsertStatement,
  BulkUpdateStatement,
  ColumnDefault,
  CreateBulkCreateStoredProcedureStatement,
  CreateBulkDeleteStoredProcedureStatement,
  CreateBulkUpdateStoredProcedureStatement,
  CreateCreateStoredProcedureStatement,
  CreateDeleteStoredProcedureStatement,
  CreateIndexStatement,
  CreateNestedReadStoredProcedureStatement,
  DropTriggerStatement,
  CreateReadStoredProcedureStatement,
  CreateTableStatement,
  CreateTriggerStatement,
  CreateUpdateStoredProcedureStatement,
  DefaultStatementTextRenderer,
  DeleteStatement,
  DropIndexStatement,
  DropRoutineStatement,
  DropTableStatement,
  eq,
  ForeignKey,
  ForeignKeyStatement,
  RebuildColumn,
  RebuildTableStatement,
  NestedSelectBuilder,
  NotNull,
  PrimaryKey,
  ReferentialAction,
  InsertStatement,
  SelectInsertedIdStatement,
  SelectStatement,
  SqlSeedStatement,
  StatementTextRenderer,
  UniqueConstraint,
  UpdateStatement,
  Where,
} from "@deterministic-code/datasources";
import { describe, expect, it } from "vitest";
import { MysqlCreateTableStatementRenderer } from "./MysqlCreateTableStatementRenderer.ts";
import { MysqlDriver } from "./MysqlDriver.ts";
import { fitMysqlIdentifier } from "./MysqlIdentifier.ts";
import { MysqlStatementRenderer } from "./MysqlStatementRenderer.ts";

describe("MysqlStatementRenderer", () => {
  const renderer = new StatementTextRenderer(t => new MysqlStatementRenderer(t));

  it("renders inserted id and create table", () => {
    expect(renderer.render(new SelectInsertedIdStatement("users", "id"))).toBe(
      "SELECT LAST_INSERT_ID() AS id",
    );
    expect(renderer.render(new InsertStatement("users", [{ name: "name", value: "ada" }], "id"))).toBe(
      "INSERT INTO users (name) VALUES (:name)\nGO\nSELECT LAST_INSERT_ID() AS id",
    );
    expect(
      renderer.render(
        new BulkInsertStatement(
          "users",
          ["name"],
          [[{ name: "name", value: "ada" }], [{ name: "name", value: "bea" }]],
          "id",
        ),
      ),
    ).toBe(
      "INSERT INTO users (name) VALUES (:name__0), (:name__1)\nGO\nSELECT LAST_INSERT_ID() AS id UNION ALL SELECT LAST_INSERT_ID() + 1 AS id",
    );

    const create = new CreateTableStatement(
      "orders",
      [
        { name: "id", type: "INTEGER", default: new ColumnDefault("0", "df_id"), notNull: new NotNull("nn_id") },
        { name: "user_id", type: "INTEGER" },
      ],
      [
        new PrimaryKey("pk_orders", ["id"]),
        new ForeignKey("fk_orders_user", ["user_id"], "users", ["id"], ReferentialAction.Cascade),
      ],
    );
    expect(renderer.render(create)).toBe(new MysqlCreateTableStatementRenderer().render(create));
    expect(renderer.render(new SelectStatement({ table: "users", fields: ["id"] }))).toBe(
      "SELECT id FROM users",
    );
  });

  it("renders a named default without a constraint", () => {
    const sql = renderer.render(
      new CreateTableStatement("genders", [
        { name: "uuid", type: "uuid", default: new ColumnDefault("(UUID())", "df_uuid"), notNull: new NotNull("nn_uuid") },
      ]),
    );
    expect(sql).toBe(`CREATE TABLE genders (
    uuid CHAR(36) DEFAULT (UUID()) NOT NULL
)`);
    expect(sql).not.toContain("CONSTRAINT");
  });

  it("renders type default and identity", () => {
    const create = new CreateTableStatement("users", [
      { name: "id", type: "int", default: new ColumnDefault("0"), notNull: new NotNull(), identity: true },
    ]);
    expect(renderer.render(create)).toBe(
      `CREATE TABLE users (
    id INT AUTO_INCREMENT DEFAULT 0 NOT NULL
)`,
    );
    expect(DefaultStatementTextRenderer.instance.render(create)).toBe(
      `CREATE TABLE users (
    id int DEFAULT 0 NOT NULL
)`,
    );
  });

  it("renders bulk update as join", () => {
    const update = new BulkUpdateStatement("parents", ["label"], ["id"], [
      { fields: [{ name: "label", value: "a" }], ids: [{ name: "id", value: 1 }] },
      { fields: [{ name: "label", value: "b" }], ids: [{ name: "id", value: 2 }] },
    ]);
    expect(renderer.render(update)).toBe(
      "UPDATE parents JOIN (SELECT :label__0 AS label, :id__0 AS id UNION ALL SELECT :label__1 AS label, :id__1 AS id) AS data ON parents.id = data.id SET parents.label = data.label",
    );
    const quoted = new BulkUpdateStatement("order", ["label"], ["id"], [
      { fields: [{ name: "label", value: "a" }], ids: [{ name: "id", value: 1 }] },
    ]);
    expect(renderer.render(quoted)).toContain("UPDATE `order` JOIN");
    const mixed = new BulkUpdateStatement("OldParents", ["label"], ["id"], [
      { fields: [{ name: "label", value: "a" }], ids: [{ name: "id", value: 1 }] },
    ]);
    expect(renderer.render(mixed)).toContain("UPDATE `OldParents` JOIN");
    const keyed = new BulkUpdateStatement("contact_settings", ["value"], ["key"], [
      { fields: [{ name: "value", value: "v" }], ids: [{ name: "key", value: "k0" }] },
    ]);
    expect(renderer.render(keyed)).toContain("AS `key`");
    expect(renderer.render(keyed)).toContain(".`key` = data.`key`");
  });

  it("quotes reserved key in update where", () => {
    const dialect = new MysqlDriver().statementRenderer;
    expect(
      dialect.render(
        new UpdateStatement("contact_settings", [{ name: "value", value: "v" }], new Where("key", eq, "k0")),
      ),
    ).toContain("`key` =");
  });

  it("renders alter, trigger, and drop statements", () => {
    expect(
      renderer.render(
        new AlterTableStatement("users", { kind: "alterColumn", column: { name: "id", type: "int", identity: true } }),
      ),
    ).toBe("ALTER TABLE users MODIFY COLUMN id INT AUTO_INCREMENT");
    expect(
      renderer.render(
        new AlterTableStatement("users", { kind: "addColumn", column: { name: "email", type: "TEXT" } }),
      ),
    ).toBe("ALTER TABLE users ADD COLUMN email TEXT");
    expect(
      renderer.render(
        new AlterTableStatement("users", {
          kind: "addColumn",
          column: { name: "age", type: "int", default: new ColumnDefault("0"), notNull: new NotNull() },
        }),
      ),
    ).toContain("DEFAULT");
    expect(renderer.render(new DropIndexStatement("ix_users_email", "users"))).toBe(
      "DROP INDEX ix_users_email ON users",
    );
    expect(renderer.render(new CreateTriggerStatement("users", "tr_users", "updated", "id"))).toBe(
      "CREATE TRIGGER tr_users BEFORE UPDATE ON users\nFOR EACH ROW SET NEW.updated = (UTC_TIMESTAMP(3))",
    );
    expect(renderer.render(new DropRoutineStatement("sp_users"))).toBe("DROP PROCEDURE IF EXISTS sp_users");
    const dialect = new MysqlDriver().statementRenderer;
    expect(dialect.render(new BulkInsertStatement("users", ["id"], [[{ name: "id", value: 1 }]]))).toContain("INSERT");
    expect(dialect.render(new BulkDeleteStatement("users", ["id"], [[{ name: "id", value: 1 }]]))).toContain("DELETE");
    expect(dialect.render(new DeleteStatement("users", new Where("id", eq, 1)))).toContain("DELETE");
    expect(dialect.render(new UpdateStatement("users", [{ name: "n", value: 1 }], new Where("id", eq, 1)))).toContain("UPDATE");
    expect(dialect.render(new DropTableStatement("users"))).toContain("DROP TABLE");
    expect(dialect.render(new CreateIndexStatement("ix_users_id", "users", ["id"]))).toContain("INDEX");
    expect(dialect.render(new ForeignKeyStatement("orders", "fk_orders_user", ["user_id"], "users", ["id"]))).toContain(
      "FOREIGN KEY",
    );
    expect(dialect.render(new ForeignKeyStatement("orders", "fk_orders_user", ["user_id"], "users", ["id"], "drop"))).toContain(
      "DROP FOREIGN KEY",
    );
    expect(
      dialect.render(new SqlSeedStatement("users", [{ column: "id", field: { type: "integer" }, value: 1 }])),
    ).toContain("INSERT");
    expect(
      dialect.render(
        new SqlSeedStatement("users", [{ column: "id", field: { type: "integer" }, value: 1 }], "delete"),
      ),
    ).toContain("DELETE");
    expect(
      dialect.render(
        new SqlSeedStatement("order", [
          { column: "flag", field: { type: "boolean" }, value: "True" },
          { column: "when", field: { type: "datetime", defaultValue: "UtcNow" }, value: null },
          { column: "local", field: { type: "datetime", defaultValue: "Now" }, value: null },
          { column: "uid", field: { type: "uuid", defaultValue: "NewId" }, value: null },
          { column: "on", field: { type: "boolean", defaultValue: "true" }, value: null },
          { column: "off", field: { type: "boolean", defaultValue: "false" }, value: null },
          { column: "note", field: { type: "string", defaultValue: "hi" }, value: null },
          { column: "empty", field: { type: "string" }, value: null },
          { column: "ok", field: { type: "boolean" }, value: true },
          { column: "yes", field: { type: "boolean" }, value: "true" },
          { column: "one", field: { type: "boolean" }, value: 1 },
          { column: "no", field: { type: "boolean" }, value: false },
          { column: "blob", field: { type: "binary" }, value: "ab" },
        ]),
      ),
    ).toContain("INSERT");
    expect(dialect.render(new CreateTriggerStatement("order", "select", "updated", "id"))).toContain("TRIGGER");
    expect(
      dialect.render(
        new CreateNestedReadStoredProcedureStatement(
          "ReadContactsByEmail",
          new NestedSelectBuilder().build({
            name: "Contact",
            key: "Id",
            properties: ["Id", "Email"],
            relations: [],
          }),
          [{ path: "Contact.Email", parameter: { name: "email", type: "varchar" } }],
        ),
      ),
    ).toContain("CREATE PROCEDURE");
    expect(dialect.render(new SelectStatement({ table: "order", fields: ["id"], where: new Where("id", eq, 1) }))).toContain(
      "SELECT",
    );
  });

  it("renders create/read/update stored procedure statements", () => {
    expect(
      renderer.render(
        new CreateCreateStoredProcedureStatement("CreateUsers", "users", ["id", "name"], [{ name: "name", type: "TEXT" }], "id", "INT", ["name"]),
      ),
    ).toContain("CREATE PROCEDURE CreateUsers");
    expect(
      renderer.render(
        new CreateCreateStoredProcedureStatement(
          "CreateUsersGenerated",
          "users",
          ["id", "name"],
          [{ name: "name", type: "TEXT" }],
          "id",
          "VARCHAR(36)",
          ["name"],
          true,
        ),
      ),
    ).toContain("SET new_id = UUID()");
    expect(
      renderer.render(
        new CreateReadStoredProcedureStatement("ReadUsers", "users", ["id", "name"], [], "id", "INT", [], []),
      ),
    ).toContain("ORDER BY t.id");
    expect(
      renderer.render(
        new CreateReadStoredProcedureStatement(
          "ReadUsersById",
          "users",
          ["id", "name"],
          [{ name: "id", type: "INT" }],
          "id",
          "INT",
          [],
          ["id"],
        ),
      ),
    ).toContain("WHERE t.id = id");
    expect(
      renderer.render(
        new CreateUpdateStoredProcedureStatement(
          "UpdateUsersByIdVersion",
          "users",
          ["id", "name", "version"],
          [{ name: "id", type: "INT" }, { name: "version", type: "INT" }, { name: "name", type: "TEXT" }],
          "id",
          "INT",
          ["name"],
          ["id", "version"],
        ),
      ),
    ).toContain("WHERE t.id = id AND t.version = version");
    expect(
      renderer.render(
        new CreateUpdateStoredProcedureStatement(
          "UpdateUsersAudit",
          "users",
          ["id", "name", "updated"],
          [{ name: "id", type: "INT" }, { name: "name", type: "TEXT" }, { name: "new_updated", type: "DATETIME" }],
          "id",
          "INT",
          ["name"],
          ["id"],
          false,
          "updated",
        ),
      ),
    ).toContain("t.updated = new_updated");
    expect(
      renderer.render(
        new CreateUpdateStoredProcedureStatement(
          "UpdateUsersAuditMissing",
          "users",
          ["id", "name", "updated"],
          [{ name: "id", type: "INT" }, { name: "name", type: "TEXT" }],
          "id",
          "INT",
          ["name"],
          [],
          false,
          "updated",
        ),
      ),
    ).toContain("UPDATE users t");
    expect(
      renderer.render(
        new CreateDeleteStoredProcedureStatement(
          "DeleteUsersById",
          "users",
          ["id"],
          [{ name: "id", type: "BIGINT" }],
          "id",
          "INT",
          [],
          ["id"],
        ),
      ),
    ).toContain("IN id BIGINT");
    expect(
      renderer.render(
        new CreateDeleteStoredProcedureStatement("DeleteUsersByKey", "users", ["id"], [{ name: "id", type: "INT" }], "id", "INT", [], []),
      ),
    ).toContain("WHERE t.id = id");
    expect(() =>
      renderer.render(
        new CreateDeleteStoredProcedureStatement("DeleteUsersByKeyMissing", "users", ["id"], [], "id", "INT", [], []),
      ),
    ).toThrow('missing parameter "id"');
    expect(
      renderer.render(
        new CreateReadStoredProcedureStatement("ReadUsersByName", "users", ["id", "name"], [{ name: "name", type: "INT" }], "id", "INT", [], ["name"]),
      ),
    ).toContain("IN name INT");
    expect(
      renderer.render(
        new CreateDeleteStoredProcedureStatement("DeleteUsersByName", "users", ["id"], [{ name: "name", type: "INT" }], "id", "INT", [], ["name"]),
      ),
    ).toContain("IN name INT");
    const payload = { name: "payload", type: "JSON" };
    const bulkCreate = renderer.render(new CreateBulkCreateStoredProcedureStatement("BulkCreateUsers", "users", [payload], payload, "id", "INT"));
    expect(bulkCreate).toContain("JSON_TABLE");
    expect(bulkCreate).toContain("JSON_ARRAYAGG");
    expect(bulkCreate).not.toContain("WHILE");
    const binary = renderer.render(new CreateBulkCreateStoredProcedureStatement(
      "bulk_create_user",
      "users",
      [{ name: "updated", type: "binary" }],
      { name: "payload", type: "payload" },
      "id",
      "int",
    ));
    expect(binary).toContain("FROM_BASE64(updated)");
    expect(binary).toContain("updated TEXT PATH '$.updated'");
    expect(renderer.render(new CreateBulkCreateStoredProcedureStatement(
      "bulk_create_setting",
      "contact_settings",
      [{ name: "contact_id", type: "int" }, { name: "key", type: "string" }],
      { name: "payload", type: "payload" },
      "contact_id",
      "int",
      false,
    ))).not.toContain("OUT ids");
    const update = renderer.render(new CreateBulkUpdateStoredProcedureStatement(
      "bulk_update_setting",
      "contact_settings",
      [{ name: "contact_id", type: "int" }, { name: "key", type: "string" }, { name: "value", type: "string" }],
      { name: "payload", type: "payload" },
      "contact_id",
      "int",
      ["contact_id", "key"],
    ));
    expect(update).toContain("AND");
    expect(update).toContain("COLLATE utf8mb4_0900_ai_ci");
    const createSql = renderer.render(
      new CreateCreateStoredProcedureStatement("CreateUsers", "users", ["id", "name"], [{ name: "name", type: "TEXT" }], "id", "INT", ["name"]),
    );
    expect(createSql).toMatch(/\nGO\nCREATE PROCEDURE/);
    expect(createSql.trimEnd()).toMatch(/END;$/);
    expect(createSql.trimEnd()).not.toMatch(/GO;?$/);
    expect(
      renderer.render(new CreateBulkUpdateStoredProcedureStatement("BulkUpdateUsers", "users", [payload], payload, "id", "INT")),
    ).toContain("JSON_TABLE");
    expect(
      renderer.render(
        new CreateBulkDeleteStoredProcedureStatement(
          "BulkDeleteUsers",
          "users",
          [{ name: "id", type: "INT" }],
          { name: "payload", type: "JSON" },
          "id",
          "INT",
        ),
      ),
    ).toContain("JSON_TABLE");
    expect(
      renderer.render(
        new CreateBulkDeleteStoredProcedureStatement(
          "BulkDeleteUsersByKeyType",
          "users",
          [{ name: "id", type: "INT" }],
          { name: "payload", type: "JSON" },
          "id",
          "INT",
        ),
      ),
    ).toContain("id INT PATH '$.id'");
    expect(() =>
      renderer.render(
        new CreateBulkDeleteStoredProcedureStatement(
          "BulkDeleteUsersByKeyTypeMissing",
          "users",
          [],
          { name: "payload", type: "JSON" },
          "id",
          "INT",
        ),
      ),
    ).toThrow('missing key column "id"');
  });

  it("renders a mysql table rebuild", () => {
    const rebuilt = renderer.render(
      new RebuildTableStatement(
        "users",
        new CreateTableStatement("users", [
          { name: "id", type: "INT" },
          { name: "age", type: "INT" },
        ]),
        [
          new RebuildColumn("id", "id"),
          new RebuildColumn("age", "age", "INT"),
          new RebuildColumn("name", "name", "VARCHAR"),
          new RebuildColumn("at", "at", "DATETIME"),
          new RebuildColumn("blob", "blob", "BLOB"),
          new RebuildColumn("amt", "amt", "DECIMAL"),
          new RebuildColumn("other", "other", "JSON"),
          new RebuildColumn("flag", undefined, undefined, "1"),
          new RebuildColumn("empty"),
        ],
        [new CreateIndexStatement("ix_users_age", "users", ["age"])],
      ),
    );
    expect(rebuilt.startsWith("SET FOREIGN_KEY_CHECKS = 0")).toBe(true);
    expect(rebuilt).toContain("users__new");
    expect(rebuilt).toContain("CAST");
    expect(rebuilt).toContain("SIGNED");
    expect(rebuilt).toContain("CHAR");
    expect(rebuilt).toContain("DATETIME");
    expect(rebuilt).toContain("BINARY");
    expect(rebuilt).toContain("DECIMAL");
    expect(rebuilt).toContain("SELECT id, CAST(age AS SIGNED), CAST(name AS CHAR), CAST(at AS DATETIME), CAST(`blob` AS BINARY), CAST(amt AS DECIMAL), CAST(other AS CHAR), 1, NULL FROM users");
    expect(rebuilt).toContain("ix_users_age");
    const indexAt = rebuilt.indexOf("ix_users_age");
    const renameAt = rebuilt.indexOf("RENAME TABLE");
    const dropAt = rebuilt.indexOf("users__old");
    expect(indexAt).toBeGreaterThanOrEqual(0);
    expect(indexAt).toBeLessThan(renameAt);
    expect(renameAt).toBeLessThan(dropAt);
    expect(rebuilt.endsWith("SET FOREIGN_KEY_CHECKS = 1")).toBe(true);
  });

  it("shortens index, foreign key, trigger, and constraint names the same way on drop", () => {
    const index = "game_journey_settings_game_journey_setting_category_type_id_index";
    const foreignKey = "game_journey_settings_game_journey_setting_category_type_id_foreign_key";
    const trigger = "trg_game_journey_setting_category_preference_option_values_updated_at";
    const unique = "game_journey_settings_external_reference_code_value_unique_constraint";
    const same = (sql: string, name: string) => {
      const fitted = fitMysqlIdentifier(name);
      expect(fitted.length).toBeLessThanOrEqual(64);
      expect(fitted).not.toBe(name);
      expect(sql).toContain(fitted);
      expect(sql).not.toContain(name);
    };
    same(renderer.render(new CreateIndexStatement(index, "game_journey_settings", ["category_type_id"])), index);
    const uniqueIndex = renderer.render(
      new CreateIndexStatement(index, "game_journey_settings", ["category_type_id"], true),
    );
    same(uniqueIndex, index);
    expect(uniqueIndex.startsWith("CREATE UNIQUE INDEX ")).toBe(true);
    same(renderer.render(new DropIndexStatement(index, "game_journey_settings")), index);
    same(
      renderer.render(new ForeignKeyStatement("orders", foreignKey, ["category_type_id"], "categories", ["id"])),
      foreignKey,
    );
    same(
      renderer.render(new ForeignKeyStatement("orders", foreignKey, ["category_type_id"], "categories", ["id"], "drop")),
      foreignKey,
    );
    same(renderer.render(new CreateTriggerStatement("game_journey_settings", trigger, "updated", "id")), trigger);
    same(renderer.render(new DropTriggerStatement(trigger, "game_journey_settings")), trigger);
    same(
      renderer.render(
        new CreateTableStatement("orders", [{ name: "category_type_id", type: "INT" }], [
          new ForeignKey(foreignKey, ["category_type_id"], "categories", ["id"]),
          new UniqueConstraint(unique, ["category_type_id"]),
        ]),
      ),
      foreignKey,
    );
    same(
      renderer.render(
        new CreateTableStatement("orders", [{ name: "category_type_id", type: "INT" }], [
          new UniqueConstraint(unique, ["category_type_id"]),
        ]),
      ),
      unique,
    );
    same(
      renderer.render(new AlterTableStatement("orders", { kind: "addConstraint", constraint: new UniqueConstraint(unique, ["category_type_id"]) })),
      unique,
    );
    same(
      renderer.render(new AlterTableStatement("orders", { kind: "dropConstraint", name: unique })),
      unique,
    );
  });

  it("rejects a rebuild recreate that is not an index or trigger", () => {
    expect(() =>
      renderer.render(
        new RebuildTableStatement(
          "users",
          new CreateTableStatement("users", [{ name: "id", type: "INT" }]),
          [new RebuildColumn("id", "id")],
          [new DropTableStatement("users")],
        ),
      ),
    ).toThrow("DropTableStatement cannot be recreated during a table rebuild");
  });
});
