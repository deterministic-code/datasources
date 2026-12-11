import type { Type } from "@deterministic-code/deterministic-generators-common/parser";
import {
  crudRoutineName,
  fieldOf,
  paramsOf,
  selectFieldsOf,
  setFieldsOf,
  type CmpName,
  type CrudAtom,
  type CrudMethod,
  type CrudParam,
  type SelectField,
} from "./crud-method.ts";

export type CrudSourceLang = "csharp" | "typescript" | "rust";

export type OptimisticConcurrency = {
  property: string;
  increment: boolean;
  ids: string[];
};

export type CrudSourceOptions = {
  lang: CrudSourceLang;
  parsed: CrudMethod;
  bound: Type;
  serviceName: string;
  typeName: string;
  methodName: string;
  convertFields: (name: string) => string;
  toNative: (specType: string) => string;
  procedures: boolean;
  createTypeName?: string;
  createFields?: string[];
  optimisticConcurrency?: OptimisticConcurrency;
  readColumns?: string[];
};

const cmp: Record<CmpName, { cs: string; ts: string; rs: string }> = {
  eq: { cs: "eq", ts: "eq", rs: "equals" },
  ne: { cs: "ne", ts: "ne", rs: "not_equals" },
  gt: { cs: "gt", ts: "gt", rs: "greater_than" },
  lt: { cs: "lt", ts: "lt", rs: "less_than" },
  ge: { cs: "ge", ts: "ge", rs: "greater_than_or_equal" },
  le: { cs: "le", ts: "le", rs: "less_than_or_equal" },
};

const ident = (options: CrudSourceOptions, field: string): string =>
  options.convertFields(field);

const aggName = (fn: string): string => fn[0]!.toUpperCase() + fn.slice(1);

const fieldExpr = (options: CrudSourceOptions, field: SelectField): string => {
  if (field.kind === "column") {
    const name = `"${ident(options, field.field)}"`;
    return options.lang === "rust" ? `${name}.to_string()` : name;
  }
  const column = field.field === "*" ? "*" : ident(options, field.field);
  if (options.lang === "csharp") return `Aggregate.${aggName(field.fn)}("${column}")`;
  if (options.lang === "rust") return `Aggregate::${field.fn}("${column}")`;
  return `Aggregate.${field.fn}("${column}")`;
};

const paramList = (options: CrudSourceOptions, params: CrudParam[]): string => {
  if (options.parsed.verb === "create") {
    const type = options.createTypeName ?? options.typeName;
    if (options.lang === "csharp") return `${type} input`;
    return `input: ${type}`;
  }
  if (options.parsed.itemKeyed) {
    if (options.lang === "csharp") return `${options.typeName} item`;
    if (options.lang === "rust") {
      const mut =
        options.parsed.verb === "update" && options.optimisticConcurrency?.increment === true ? "mut " : "";
      return `${mut}item: ${options.typeName}`;
    }
    return `item: ${options.typeName}`;
  }
  return params
    .map((param) => {
      const name = ident(options, param.field);
      const type = options.toNative(param.type);
      if (options.lang === "csharp") return `${type} ${name}`;
      if (options.lang === "rust") return `${name}: ${type}`;
      return `${name}: ${type}`;
    })
    .join(", ");
};

const returnType = (options: CrudSourceOptions): string => {
  const { parsed, typeName, lang, bound, toNative } = options;
  if (parsed.verb === "create") {
    if (lang === "csharp") return `Task<${typeName}>`;
    if (lang === "rust") return `Result<${typeName}>`;
    return `Promise<${typeName}>`;
  }
  if (parsed.verb !== "get") {
    if (lang === "csharp") return "Task<Response>";
    if (lang === "rust") return "Result<Response>";
    return "Promise<Response>";
  }
  const inner = (): string => {
    if (parsed.aggregate !== undefined && parsed.groupBy.length === 0) {
      if (parsed.aggregate.fn === "count") return toNative("integer");
      return toNative(fieldOf(bound, parsed.aggregate.field!).type);
    }
    if (parsed.projection !== undefined) {
      return toNative(fieldOf(bound, parsed.projection).type);
    }
    return typeName;
  };
  const core = inner();
  if (lang === "csharp") {
    if (parsed.aggregate !== undefined && parsed.groupBy.length === 0) return `Task<${core}>`;
    if (parsed.single) return `Task<${core}?>`;
    return `Task<IReadOnlyList<${core}>>`;
  }
  if (lang === "rust") {
    if (parsed.single && parsed.aggregate === undefined) return `Result<Option<${core}>>`;
    if (parsed.aggregate !== undefined && parsed.groupBy.length === 0) return `Result<${core}>`;
    return `Result<Vec<${core}>>`;
  }
  if (parsed.single && parsed.aggregate === undefined) return `Promise<${core} | undefined>`;
  if (parsed.aggregate !== undefined && parsed.groupBy.length === 0) return `Promise<${core}>`;
  return `Promise<${core}[]>`;
};

const whereCs = (options: CrudSourceOptions, predicate: CrudAtom[]): string => {
  if (predicate.length === 0) return "null";
  const first = predicate[0]!;
  let expr = `new Where("${ident(options, first.field)}", ${cmp[first.op].cs}, Datasources.Value.From(${ident(options, first.field)}))`;
  for (const atom of predicate.slice(1)) {
    expr += `.And("${ident(options, atom.field)}", ${cmp[atom.op].cs}, Datasources.Value.From(${ident(options, atom.field)}))`;
  }
  return expr;
};

const whereTs = (options: CrudSourceOptions, predicate: CrudAtom[]): string => {
  if (predicate.length === 0) return "undefined";
  const first = predicate[0]!;
  let expr = `new Where("${ident(options, first.field)}", ${cmp[first.op].ts}, ${ident(options, first.field)})`;
  for (const atom of predicate.slice(1)) {
    expr += `.and("${ident(options, atom.field)}", ${cmp[atom.op].ts}, ${ident(options, atom.field)})`;
  }
  return expr;
};

const whereRs = (options: CrudSourceOptions, predicate: CrudAtom[]): string => {
  if (predicate.length === 0) return "None";
  const atom = (item: CrudAtom): string =>
    `Operator::${cmp[item.op].rs}("${ident(options, item.field)}", Value::from(${ident(options, item.field)}.clone()))`;
  if (predicate.length === 1) return `Where::new(${atom(predicate[0]!)})`;
  let expr = atom(predicate[0]!);
  for (const item of predicate.slice(1)) expr = `Operator::and(${expr}, ${atom(item)})`;
  return `Where::new(${expr})`;
};

const columnSrc = (options: CrudSourceOptions, name: string): string =>
  options.lang === "rust" ? `"${name}".to_string()` : `"${name}"`;

const selectFieldsSrc = (options: CrudSourceOptions): string => {
  const { parsed, readColumns } = options;
  if (
    parsed.verb === "get" &&
    parsed.aggregate === undefined &&
    parsed.projection === undefined &&
    readColumns !== undefined
  ) {
    return readColumns.map((name) => columnSrc(options, name)).join(", ");
  }
  return selectFieldsOf(parsed, options.bound)
    .map((field) => fieldExpr(options, field))
    .join(", ");
};

const orderSrc = (options: CrudSourceOptions): string => {
  const { parsed, lang } = options;
  if (parsed.orderBy.length === 0) return "";
  const items = parsed.orderBy.map((order) => {
    const col = ident(options, order.field);
    if (lang === "csharp") return `OrderBy.${order.direction === "desc" ? "Desc" : "Asc"}("${col}")`;
    if (lang === "rust") return `OrderBy::${order.direction}("${col}")`;
    return `OrderBy.${order.direction}("${col}")`;
  });
  return items.join(", ");
};

const routine = (options: CrudSourceOptions): string =>
  crudRoutineName(options.serviceName, options.parsed.name);

const execParamsCs = (options: CrudSourceOptions, params: CrudParam[]): string => {
  if (options.parsed.itemKeyed) {
    const fields = [
      ...setFieldsOf(options.parsed, options.bound),
      ...options.parsed.predicate.map((atom) => ({ name: atom.field })),
    ];
    if (fields.length === 0) {
      return setFieldsOf({ ...options.parsed, setFields: undefined, predicate: [] }, options.bound)
        .map((field) => `new Parameter("${ident(options, field.name)}", Datasources.Value.From(item.${ident(options, field.name)}))`)
        .join(", ");
    }
    return fields
      .map((field) => `new Parameter("${ident(options, field.name)}", Datasources.Value.From(item.${ident(options, field.name)}))`)
      .join(", ");
  }
  return params
    .map((param) => `new Parameter("${ident(options, param.field)}", Datasources.Value.From(${ident(options, param.field)}))`)
    .join(", ");
};

const csharpSelect = (options: CrudSourceOptions, where: string): string => {
  const fields = selectFieldsSrc(options);
  const orders = orderSrc(options);
  const group = options.parsed.groupBy.map((field) => `"${ident(options, field)}"`).join(", ");
  const lines = [
    `            Table = "${options.typeName}",`,
    `            Fields = [${fields}],`,
  ];
  if (where !== "null") lines.push(`            Where = ${where},`);
  if (group.length > 0) lines.push(`            GroupBy = [${group}],`);
  if (orders.length > 0) lines.push(`            OrderBy = [${orders}],`);
  if (options.parsed.single || (options.parsed.aggregate !== undefined && options.parsed.groupBy.length === 0)) {
    lines.push("            Limit = 1,");
  }
  return `        var query = new SelectStatement(new()\n        {\n${lines.join("\n")}\n        });`;
};

const occTokenValue = (options: CrudSourceOptions, tokenExpr: string, name: string): string =>
  name === options.optimisticConcurrency!.property ? tokenExpr : `item.${name}`;

const occWhereCs = (options: CrudSourceOptions, tokenExpr: string): string => {
  const token = options.optimisticConcurrency!;
  const keys = [...token.ids, token.property];
  const first = keys[0]!;
  let expr = `new Where("${first}", eq, Datasources.Value.From(${occTokenValue(options, tokenExpr, first)}))`;
  for (const name of keys.slice(1)) {
    expr += `.And("${name}", eq, Datasources.Value.From(${occTokenValue(options, tokenExpr, name)}))`;
  }
  return expr;
};

const occWhereTs = (options: CrudSourceOptions, tokenExpr: string): string => {
  const token = options.optimisticConcurrency!;
  const keys = [...token.ids, token.property];
  const first = keys[0]!;
  let expr = `new Where("${first}", eq, ${occTokenValue(options, tokenExpr, first)})`;
  for (const name of keys.slice(1)) {
    expr += `.and("${name}", eq, ${occTokenValue(options, tokenExpr, name)})`;
  }
  return expr;
};

const occWhereRs = (options: CrudSourceOptions, tokenExpr: string): string => {
  const token = options.optimisticConcurrency!;
  const keys = [...token.ids, token.property];
  const first = keys[0]!;
  const value = (name: string): string =>
    `Value::from(${occTokenValue(options, tokenExpr, name)}.clone())`;
  let expr = `Where::binary("${first}", eq, ${value(first)})`;
  for (const name of keys.slice(1)) {
    expr += `.and("${name}", eq, ${value(name)})`;
  }
  return expr;
};

const csharpItemKeyedUpdate = (options: CrudSourceOptions): string[] => {
  const token = options.optimisticConcurrency;
  if (token === undefined) return ["        return await repository.Update(item);"];
  const increment = token.increment ? [`        item.${token.property} += 1;`] : [];
  return [
    `        var expected = item.${token.property};`,
    ...increment,
    `        var response = await repository.Update(item, ${occWhereCs(options, "expected")}, new CRUDWriteOptions { RequireOneRow = true });`,
    '        return response.RowsAffected == 1 ? response : throw new DatasourceException($"Update affected {response.RowsAffected} rows");',
  ];
};

const csharpItemKeyedDelete = (options: CrudSourceOptions): string[] => {
  const token = options.optimisticConcurrency;
  if (token === undefined) return ["        return await repository.Delete(item);"];
  return [
    `        var response = await repository.Delete(item, ${occWhereCs(options, `item.${token.property}`)}, new CRUDWriteOptions { RequireOneRow = true });`,
    '        return response.RowsAffected == 1 ? response : throw new DatasourceException($"Delete affected {response.RowsAffected} rows");',
  ];
};

const csharpCreate = (options: CrudSourceOptions): string[] => {
  const assigns = (options.createFields ?? [])
    .map((field) => `${ident(options, field)} = input.${ident(options, field)}`)
    .join(", ");
  return [
    `        var item = new ${options.typeName}${assigns.length === 0 ? "()" : ` { ${assigns} }`};`,
    "        return await repository.Create(item);",
  ];
};

const csharpBody = (options: CrudSourceOptions, params: CrudParam[]): string[] => {
  const where = whereCs(options, options.parsed.predicate);
  if (options.parsed.verb === "create") return csharpCreate(options);
  if (options.procedures) {
    const exec = `        var query = new ExecuteStoredProcedureStatement("${routine(options)}", [${execParamsCs(options, params)}]);`;
    if (options.parsed.verb === "get") return csharpGet(options, exec, true);
    return [
      exec,
      "        await foreach (var _ in repository.Read(query)) { }",
      "        return new Response(Value.Null.Instance, 0);",
    ];
  }
  if (options.parsed.verb === "get") {
    return csharpGet(options, csharpSelect(options, where), false);
  }
  if (options.parsed.verb === "update") {
    if (options.parsed.itemKeyed) return csharpItemKeyedUpdate(options);
    const sets = setFieldsOf(options.parsed, options.bound);
    const setParams = sets
      .map((field) => `new Parameter("${ident(options, field.name)}", Datasources.Value.From(${ident(options, field.name)}))`)
      .join(", ");
    const assigns = sets.map(
      (field) => `        item.${ident(options, field.name)} = ${ident(options, field.name)};`,
    );
    return [
      `        var statement = new UpdateStatement("${options.typeName}", [${setParams}], ${where});`,
      `        var item = await repository.ReadSingle(${where}) ?? new ${options.typeName}();`,
      ...assigns,
      `        return await repository.Update(item, ${where});`,
    ];
  }
  if (options.parsed.itemKeyed) return csharpItemKeyedDelete(options);
  return [
    `        var statement = new DeleteStatement("${options.typeName}", ${where});`,
    `        var item = new ${options.typeName}();`,
    "        return await repository.Delete(item, statement.Where);",
  ];
};

const csharpGet = (options: CrudSourceOptions, query: string, _proc: boolean): string[] => {
  const proj = options.parsed.projection;
  if (options.parsed.aggregate !== undefined && options.parsed.groupBy.length === 0) {
    return [query, "        await foreach (var row in repository.Read(query)) { }", "        return default;"];
  }
  if (options.parsed.single && proj === undefined) {
    return [query, "        return await repository.ReadSingle(query);"];
  }
  if (proj !== undefined) {
    const prop = ident(options, proj);
    if (options.parsed.single) {
      return [
        query,
        "        var row = await repository.ReadSingle(query);",
        `        return row?.${prop};`,
      ];
    }
    return [
      query,
      `        var rows = new List<${options.toNative(fieldOf(options.bound, proj).type)}>();`,
      "        await foreach (var row in repository.Read(query))",
      `            rows.Add(row.${prop});`,
      "        return rows;",
    ];
  }
  return [
    query,
    `        var rows = new List<${options.typeName}>();`,
    "        await foreach (var row in repository.Read(query))",
    "            rows.Add(row);",
    "        return rows;",
  ];
};

const tsItemKeyedUpdate = (options: CrudSourceOptions): string[] => {
  const token = options.optimisticConcurrency;
  if (token === undefined) return ["    return this.repository.update(item);"];
  const increment = token.increment ? [`    item.${token.property} = Number(expected) + 1;`] : [];
  return [
    `    const expected = item.${token.property};`,
    ...increment,
    `    const response = await this.repository.update(item, ${occWhereTs(options, "expected")}, { requireOneRow: true });`,
    "    if (response.rowsAffected !== 1) throw new DatasourceError(`Update affected ${response.rowsAffected} rows`);",
    "    return response;",
  ];
};

const tsItemKeyedDelete = (options: CrudSourceOptions): string[] => {
  const token = options.optimisticConcurrency;
  if (token === undefined) return ["    return this.repository.delete(item);"];
  return [
    `    const response = await this.repository.delete(item, ${occWhereTs(options, `item.${token.property}`)}, { requireOneRow: true });`,
    "    if (response.rowsAffected !== 1) throw new DatasourceError(`Delete affected ${response.rowsAffected} rows`);",
    "    return response;",
  ];
};

const tsCreate = (options: CrudSourceOptions): string[] => {
  const assigns = (options.createFields ?? []).map((field) => {
    const name = ident(options, field);
    return `    item.${name} = input.${name};`;
  });
  return [`    const item = new ${options.typeName}();`, ...assigns, "    return this.repository.create(item);"];
};

const tsBody = (options: CrudSourceOptions, params: CrudParam[]): string[] => {
  const where = whereTs(options, options.parsed.predicate);
  if (options.parsed.verb === "create") return tsCreate(options);
  if (options.procedures) {
    const exec = `    const query = new ExecuteStoredProcedureStatement("${routine(options)}", [${params
      .map((param) => `{ name: "${ident(options, param.field)}", value: ${ident(options, param.field)} }`)
      .join(", ")}]);`;
    return tsGetOrWrite(options, exec);
  }
  if (options.parsed.verb === "get") {
    const fields = selectFieldsSrc(options);
    const orders = orderSrc(options);
    const group = options.parsed.groupBy.map((field) => `"${ident(options, field)}"`).join(", ");
    const parts = [`table: "${options.typeName}"`, `fields: [${fields}]`];
    if (where !== "undefined") parts.push(`where: ${where}`);
    if (group.length > 0) parts.push(`groupBy: [${group}]`);
    if (orders.length > 0) parts.push(`orderBy: [${orders}]`);
    if (options.parsed.single || (options.parsed.aggregate !== undefined && options.parsed.groupBy.length === 0)) {
      parts.push("limit: 1");
    }
    return tsGetOrWrite(options, `    const query = new SelectStatement({ ${parts.join(", ")} });`);
  }
  if (options.parsed.verb === "update") {
    if (options.parsed.itemKeyed) return tsItemKeyedUpdate(options);
    const sets = setFieldsOf(options.parsed, options.bound);
    const setParams = sets
      .map((field) => `{ name: "${ident(options, field.name)}", value: ${ident(options, field.name)} }`)
      .join(", ");
    const assigns = sets.map(
      (field) => `    item.${ident(options, field.name)} = ${ident(options, field.name)};`,
    );
    return [
      `    const statement = new UpdateStatement("${options.typeName}", [${setParams}], ${where});`,
      `    const item = (await this.repository.readSingle(statement.where)) ?? new ${options.typeName}();`,
      ...assigns,
      "    return this.repository.update(item, statement.where);",
    ];
  }
  if (options.parsed.itemKeyed) return tsItemKeyedDelete(options);
  return [
    `    const statement = new DeleteStatement("${options.typeName}", ${where});`,
    `    const item = {} as ${options.typeName};`,
    "    return this.repository.delete(item, statement.where);",
  ];
};

const tsGetOrWrite = (options: CrudSourceOptions, query: string): string[] => {
  if (options.parsed.verb !== "get") {
    return [query, "    for await (const _ of this.repository.read(query)) { /* executed */ }", "    return new Response(null, 0);"];
  }
  const proj = options.parsed.projection;
  if (options.parsed.aggregate !== undefined && options.parsed.groupBy.length === 0) {
    return [query, "    for await (const row of this.repository.read(query)) { void row; }", "    return 0 as never;"];
  }
  if (options.parsed.single && proj === undefined) {
    return [query, "    return this.repository.readSingle(query);"];
  }
  if (proj !== undefined) {
    const prop = ident(options, proj);
    if (options.parsed.single) {
      return [query, "    const row = await this.repository.readSingle(query);", `    return row?.${prop};`];
    }
    return [
      query,
      `    const rows: Array<${options.toNative(fieldOf(options.bound, proj).type)}> = [];`,
      "    for await (const row of this.repository.read(query)) rows.push(row." + prop + ");",
      "    return rows;",
    ];
  }
  return [
    query,
    `    const rows: ${options.typeName}[] = [];`,
    "    for await (const row of this.repository.read(query)) rows.push(row);",
    "    return rows;",
  ];
};

const rustItemKeyedUpdate = (options: CrudSourceOptions): string[] => {
  const token = options.optimisticConcurrency;
  if (token === undefined) return ["        self.repository.update(item.clone(), None, None).await"];
  const increment = token.increment ? [`        item.${token.property} += 1;`] : [];
  return [
    `        let expected = item.${token.property}.clone();`,
    ...increment,
    `        let clause = ${occWhereRs(options, "expected")};`,
    "        let response = self.repository.update(item.clone(), Some(&clause), Some(&CRUDWriteOptions { require_one_row: true })).await?;",
    "        if response.rows_affected != 1 {",
    '            return Err(DatasourceError::message(format!("Update affected {} rows", response.rows_affected)));',
    "        }",
    "        Ok(response)",
  ];
};

const rustItemKeyedDelete = (options: CrudSourceOptions): string[] => {
  const token = options.optimisticConcurrency;
  if (token === undefined) return ["        self.repository.delete(item.clone(), None, None).await"];
  return [
    `        let clause = ${occWhereRs(options, `item.${token.property}`)};`,
    "        let response = self.repository.delete(item.clone(), Some(&clause), Some(&CRUDWriteOptions { require_one_row: true })).await?;",
    "        if response.rows_affected != 1 {",
    '            return Err(DatasourceError::message(format!("Delete affected {} rows", response.rows_affected)));',
    "        }",
    "        Ok(response)",
  ];
};

const rustCreate = (options: CrudSourceOptions): string[] => {
  const assigns = (options.createFields ?? []).map((field) => {
    const name = ident(options, field);
    return `        item.${name} = input.${name}.clone();`;
  });
  return [
    `        let mut item = ${options.typeName}::default();`,
    ...assigns,
    "        self.repository.create(item).await",
  ];
};

const rustBody = (options: CrudSourceOptions, params: CrudParam[]): string[] => {
  const where = whereRs(options, options.parsed.predicate);
  if (options.parsed.verb === "create") return rustCreate(options);
  if (options.procedures) {
    const execParams = params
      .map((param) => `Parameter::new("${ident(options, param.field)}", Value::from(${ident(options, param.field)}.clone()))`)
      .join(", ");
    const exec = `        let query = ExecuteStoredProcedureStatement::new("${routine(options)}", &[${execParams}]);`;
    return rustGetOrWrite(options, exec, true);
  }
  if (options.parsed.verb === "get") {
    const fields = selectFieldsSrc(options);
    const orders = orderSrc(options);
    const group = options.parsed.groupBy.map((field) => `"${ident(options, field)}"`).join(", ");
    const whereBind = where === "None" ? [] : [`        let clause = ${where};`];
    const fieldBind = [
      `        let fields = [${fields}];`,
      "        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();",
    ];
    const opts = [
      `            table: "${options.typeName}",`,
      "            fields: &field_refs,",
      "            aliases: &[],",
      `            where_clause: ${where === "None" ? "None" : "Some(&clause)"},`,
      "            joins: &[],",
      `            group_by: &[${group}],`,
      "            having: None,",
      `            order_by: &[${orders}],`,
      `            limit: ${options.parsed.single || (options.parsed.aggregate !== undefined && options.parsed.groupBy.length === 0) ? "Some(1)" : "None"},`,
      "            distinct: false,",
      "            offset: None,",
    ];
    return rustGetOrWrite(
      options,
      [
        ...whereBind,
        ...fieldBind,
        "        let query = SelectStatement::new(SelectStatementOptions {",
        ...opts,
        "        });",
      ].join("\n"),
      false,
    );
  }
  if (options.parsed.verb === "update") {
    if (options.parsed.itemKeyed) return rustItemKeyedUpdate(options);
    const sets = setFieldsOf(options.parsed, options.bound);
    const setParams = sets
      .map((field) => `Parameter::new("${ident(options, field.name)}", Value::from(${ident(options, field.name)}.clone()))`)
      .join(", ");
    const assigns = sets.map((field) => {
      const name = ident(options, field.name);
      return `        item.${name} = ${name};`;
    });
    return [
      `        let clause = ${where};`,
      `        let _statement = UpdateStatement::new("${options.typeName}", &[${setParams}], Some(&clause));`,
      `        let mut item = self.repository.read_single_where(&clause, None).await?.unwrap_or_default();`,
      ...assigns,
      "        self.repository.update(item.clone(), Some(&clause), None).await",
    ];
  }
  if (options.parsed.itemKeyed) return rustItemKeyedDelete(options);
  return [
    `        let clause = ${where};`,
    `        let _statement = DeleteStatement::new("${options.typeName}", Some(&clause));`,
    `        let item = ${options.typeName}::default();`,
    "        self.repository.delete(item.clone(), Some(&clause), None).await",
  ];
};

const rustGetOrWrite = (options: CrudSourceOptions, query: string, proc: boolean): string[] => {
  if (options.parsed.verb !== "get") {
    return [
      query,
      "        let _ = self.repository.read(Some(&query), None);",
      "        Ok(Response::new(Value::Null, 0, None))",
    ];
  }
  const lines = query.split("\n");
  if (options.parsed.aggregate !== undefined && options.parsed.groupBy.length === 0) {
    return [...lines, "        let _ = self.repository.read(Some(&query), None);", "        Ok(Default::default())"];
  }
  if (options.parsed.single && options.parsed.projection === undefined) {
    return [...lines, "        self.repository.read_single(Some(&query), None).await"];
  }
  const proj = options.parsed.projection;
  if (proj !== undefined) {
    const prop = ident(options, proj);
    if (options.parsed.single) {
      return [
        ...lines,
        "        Ok(self.repository.read_single(Some(&query), None).await?.map(|row| row." + prop + "))",
      ];
    }
    return [
      ...lines,
      "        let rows = self.repository.read(Some(&query), None).try_collect::<Vec<_>>().await?;",
      `        Ok(rows.into_iter().map(|row| row.${prop}).collect())`,
    ];
  }
  return [
    ...lines,
    "        self.repository.read(Some(&query), None).try_collect().await",
  ];
};

export const crudMethodSource = (options: CrudSourceOptions): string => {
  const params = paramsOf(options.parsed, options.bound);
  const extra = paramList(options, params);
  const ret = returnType(options);
  if (options.lang === "csharp") {
    const body = csharpBody(options, params).join("\n");
    return `    public async ${ret} ${options.methodName}(${extra})\n    {\n${body}\n    }`;
  }
  if (options.lang === "typescript") {
    const body = tsBody(options, params).join("\n");
    return `  async ${options.methodName}(${extra}): ${ret} {\n${body}\n  }`;
  }
  const body = rustBody(options, params).join("\n");
  return `    pub async fn ${options.methodName}(&self, ${extra}) -> ${ret} {\n${body}\n    }`;
};
