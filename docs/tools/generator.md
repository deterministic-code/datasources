# Generator tests

Paste `types.yaml`, optional `datasource.yaml` and `services.yaml`, then generate types, repositories, or services. The page calls `deterministic.generateTypes`, `generateRepositories`, and `generateServices` through an in-memory reader. Includes are not resolved. SQL migrations stay on the CLI.

<GeneratorTool />
