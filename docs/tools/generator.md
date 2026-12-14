# Generator tests

Paste `types.yaml`, optional `datasource.yaml` and `services.yaml`, then generate types, schema, repositories, services, or SQL. The page calls `deterministic.generateTypes`, `generateSchema`, `generateRepositories`, `generateServices`, and `generateDatasource` through an in-memory reader. Includes are not resolved. The SQL target uses the selected dialect. Stored procedures is `datasource.use_stored_procedures`. SQL writes the procedure migration for postgres, mysql, sqlserver, and oracle when each table has `created` and `updated` columns. Services call those routines with `ExecuteStoredProcedureStatement`. Generated repositories already accept that statement on `Read`.

<GeneratorTool />
