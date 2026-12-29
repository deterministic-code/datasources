# Repository Generation

`generate all` reads a Types Specification and writes the types, the schema maps, the repositories, CRUD services from `services.yaml`, and SQL for one language. `setup` and `generate` wire the generated registry so {{Datasource.Default|Datasource.default|default()}} binds each plural name.

See [Generate](./cli.md#generate) for flags and output paths. A `services.yaml` `crud_service` names methods with the [CRUD service methods](./crud-service-methods.md) grammar.

## User

A Types Specification is the `deterministic` directory. `types.yaml` lists each entity. Tag a type `datasource_type` when it is a table.

```yaml
version: 1.0.0
types:
  - user:
      tags:
        - datasource_type
      fields:
        - id:
            type: integer
            is_id: true
        - username:
            type: string
            size: 128
        - is_enabled:
            type: boolean
```

`generate all` writes the `User` type, the {{Users|users|users()}} repository, and SQL.

Rust wrappers generated before CLI 0.1.89 must be regenerated when moving to crate 0.1.87. The older wrappers omit `create_row` / `update_row` / `delete_row`, so child inserts fill `uuid`, `created`, and `version` with type zeros instead of leaving those columns to the database.

Author `readonly_lookup` and `cache_lookup` as `options` on the matching type in `datasource.yaml` (a list of single-key boolean maps). Unknown option names fail generate. `readonly_lookup: true` makes the generated repository read-only. Create, update, and delete stay off that class. Rows for a `datasource_type` with that option come from `datasource_seeds.yaml`, not from repository writes. `cache_lookup: true` compiles those seed rows into the generated repository: {{Read|read|read}} and {{ReadSingle|readSingle|read_single}} return that list and do not open a command. Those generated {{Read|read|read}} methods are the only lookup path; enrichment uses them. Rust's `*_row_repository` for that type returns the generated repository, so a row enrichment of it uses that cache and does not query the table. Parameterless or empty query returns every cached row; a {{Where|where|where}} filters the list in memory. `cache_lookup` requires `readonly_lookup: true` and seed rows for that type. `created` / DateAdded and `version` are set on a cached object only when that seed row has those keys. A `readonly_lookup` tag on the type is the same as the option.

```yaml
# types.yaml
- gender:
    tags: [datasource_type]
    fields:
      - id:
          type: integer
          is_id: true
      - name:
          type: string
```

```yaml
# datasource.yaml
- gender:
    options:
      - readonly_lookup: true
      - cache_lookup: true
```

A `view_type` that does not inherit a base type (`inherits` is missing, or is `dictionary`) is not a table. Generate emits no SQL for it. A dictionary view always gets a type in `types/view/`. Generate emits a repository for an unused dictionary only when `key.references` names a table; without those references, generate emits the view type only. A host field `settings: game_settings_map{}` stays enrichment on the host repository. A view that inherits a datasource type overlays that parent table.

### Ignore

Optional `ignore.yaml` lists types that generate skips. Missing the file leaves output unchanged. `datasources-cli version` does not snapshot it.

```yaml
ignore-types:
  - application: [all]
  - uri: services
```

Each entry is a type name (a `datasource_type`, or a `view_type` bound to one) and what to skip: one value or a list. Ignoring a table applies the same values to view types that inherit it.

| Value | Not generated |
| --- | --- |
| `types` | the type struct/class |
| `schema` | the generated `Schema` map |
| `repositories` | the repository and its registry entry, including tree, graph, and dictionary repositories over it; its services; its schema |
| `services` | `crud_service` entries bound to it |
| `datasource` | its table, indexes, and seed rows in the SQL migrations |
| `all` | all of the above |

An unknown type or value, or a malformed file, fails generate. `types` without `repositories` for the same name fails. `schema` without `repositories` for the same name fails. Ignoring `repositories` also ignores `schema`. A kept type must not have a field of an ignored type, a kept repository must not embed a skipped repository, and a kept table must not have a foreign key to a skipped table. Those errors name both sides. A parent and child that are both ignored succeed.

`services.yaml` stays whole. A `crud_service` bound to an ignored type is skipped and logged.

`datasource` does not emit `DROP` for an ignored table. An existing database keeps the table. A new database does not get it. Un-ignoring a type does not write a version diff; generate then includes the historical `CREATE` again.

::: dialects
```csharp
npx @deterministic-code/datasources-cli generate all --dialect csharp
```
```rust
npx @deterministic-code/datasources-cli generate all --dialect rust
```
```typescript
npx @deterministic-code/datasources-cli generate all --dialect typescript
```
:::

`generate all` writes the SQL migrations and runs migrate-up against `DATASOURCE_URL`. `--no-migrations` skips the files. `--no-auto-migrate-up` skips applying them. See [Migrations](./cli.md#migrations) to write, apply, or roll back a migration on its own.

{{Create|create|create}} returns that entity. {{ReadSingle|readSingle|read_single}} returns the same entity. `Update` and `Delete` return `Response`.

::: dialects
```csharp
using Backend.Types.Datasource;

dynamic ds = Datasource.Default;

User created = await ds.Users.Create(new User { Username = "ada", IsEnabled = true });
User? loaded = await ds.Users.ReadSingle();
created.Username = "ada-v2";
Response updated = await ds.Users.Update(created);
Response deleted = await ds.Users.Delete(created);
```
```rust
use datasources::{default, Response, Row, Value};

let ds = default()?;
let users = ds.as_ref().users();
let mut created = Row::new();
created.insert("username".into(), Value::from("ada"));
created.insert("is_enabled".into(), Value::from(true));
let mut created = users.create(&mut created).await?;
let loaded = users.read_single(None, None, None).await?;
created.insert("username".into(), Value::from("ada-v2"));
let updated: Response = users.update(&created, None).await?;
let deleted: Response = users.delete(&created, None).await?;
```
```typescript
import { Datasource } from "@deterministic-code/datasources";

const ds = Datasource.default;

const created = await ds.users.create({ id: 0, username: "ada", isEnabled: true });
const loaded = await ds.users.readSingle();
created.username = "ada-v2";
const updated = await ds.users.update(created);
const deleted = await ds.users.delete(created);
```
:::

## Nested object on a view

A singular related type on a `view_type` fills that property from the host foreign key. The inherited table keeps the key column. The expanded view drops that column because the nested object's id is the key. Create and update copy `Parent.Id` onto the missing foreign key. They do not insert the related row. The generated C# view is a `record class` of the remaining base columns plus `Parent`, not `Category : CategoryBase`.

```yaml
- category_base:
    tags: [datasource_type]
    fields:
      - id: { type: integer, is_id: true }
      - parent_id:
          references: category_base.id
          is_nullable: true
      - name: { type: string, size: 128 }
- category:
    tags: [view_type]
    inherits: category_base
    fields:
      - parent:
          type: category
          references: category_base.parent_id
          is_nullable: true
```

Read fills `Parent` with the row whose id equals `parent_id`. One level: `Parent.Parent` stays unset. A null parent leaves the nullable key null. The view type has no `parent_id` property.

## Tree and graph views

A `tree` or `graph` tag on a `view_type` fills nested children on read and writes the same nested object on {{Create|create|create}}. The inherited `datasource_type` stays a flat table. `readonly_lookup` on that view does not make the generated class read-only.

A single-parent tree. Roots are rows whose parent key is null.

```yaml
- category:
    tags: [datasource_type]
    fields:
      - id: { type: integer, is_id: true }
      - parent_category_id:
          references: category.id
          is_nullable: true
      - name: { type: string, size: 128 }
- category_tree:
    tags: [view_type, tree]
    inherits: category
    fields:
      - children:
          type: category_tree[]
          references: category.parent_category_id
```

A composite parent matches every key pair.

```yaml
- region_category_tree:
    tags: [view_type, tree]
    inherits: region_category
    fields:
      - children:
          type: region_category_tree[]
          references: [region_category.parent_region_id, region_category.parent_category_id]
```

A graph uses a `many_to_many` junction whose foreign keys both point at the node.

```yaml
- node:
    tags: [datasource_type]
    fields:
      - id: { type: integer, is_id: true }
      - value: { type: string, size: 128 }
- node_edge:
    tags: [datasource_type, many_to_many]
    fields:
      - from_node_id: { references: node.id }
      - to_node_id: { references: node.id }
- node_graph:
    tags: [view_type, graph]
    inherits: node
    fields:
      - edges:
          type: node_graph[]
          references: node_edge.from_node_id
```

`generate all` emits {{CRUDRepository|CRUDRepository|CRUDRepository}} for the view. Read uses {{TreeReadonlyEnrichmentStrategy|TreeReadonlyEnrichmentStrategy|TreeReadonlyEnrichmentStrategy}} or {{GraphReadonlyEnrichmentStrategy|GraphReadonlyEnrichmentStrategy|GraphReadonlyEnrichmentStrategy}} with a flat {{CRUDRepository|CRUDRepository|CRUDRepository}} via (same mapping, no nested fills). Write uses {{TreeCreateEnrichmentStrategy|TreeCreateEnrichmentStrategy|TreeCreateEnrichmentStrategy}} or {{GraphCreateEnrichmentStrategy|GraphCreateEnrichmentStrategy|GraphCreateEnrichmentStrategy}}. Create walks nested names parent-first. Tree Create throws {{DatasourceException|DatasourceError|DatasourceError}} when a name is already inserted. Graph Create keeps that node and still writes the edge, so a loop is valid.

::: dialects
```csharp
await trees.Create(new CategoryTree
{
    Name = "food",
    Children = [new CategoryTree { Name = "fruit", Children = [new CategoryTree { Name = "apple" }] }],
});
await graphs.Create(new NodeGraph
{
    Value = "core",
    Edges =
    [
        new NodeGraph { Value = "blade", Edges = [new NodeGraph { Value = "core" }] },
        new NodeGraph { Value = "potion" },
    ],
});
```
```rust
trees.create(CategoryTree {
    name: "food".into(),
    children: vec![CategoryTree {
        name: "fruit".into(),
        children: vec![CategoryTree { name: "apple".into(), ..Default::default() }],
        ..Default::default()
    }],
    ..Default::default()
}).await?;
```
```typescript
await trees.create(categoryTree({
  name: "food",
  children: [categoryTree({ name: "fruit", children: [categoryTree({ name: "apple" })] })],
}));
```
:::

## Users and roles

The same `user` table, plus `role` and a `user_role` junction tagged `many_to_many`. A `roles` list on `user` that references `user_role.user_id` generates a linked enrichment: {{AddLinked|addLinked|add_linked}}.

```yaml
version: 1.0.0
types:
  - user:
      tags:
        - datasource_type
      fields:
        - id:
            type: integer
            is_id: true
        - username:
            type: string
            size: 128
        - is_enabled:
            type: boolean
        - roles:
            type: role[]
            references: user_role.user_id
  - role:
      tags:
        - datasource_type
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
            size: 64
  - user_role:
      tags:
        - datasource_type
        - many_to_many
      fields:
        - user_id:
            references: user.id
        - role_id:
            references: role.id
```

::: dialects
```csharp
npx @deterministic-code/datasources-cli generate all --dialect csharp
```
```rust
npx @deterministic-code/datasources-cli generate all --dialect rust
```
```typescript
npx @deterministic-code/datasources-cli generate all --dialect typescript
```
:::

`generate all` writes the SQL migrations and runs migrate-up against `DATASOURCE_URL`. `--no-migrations` skips the files. `--no-auto-migrate-up` skips applying them. See [Migrations](./cli.md#migrations) to write, apply, or roll back a migration on its own.

Create a role, then a user that lists that role. {{Create|create|create}} writes the junction row. {{ReadSingle|readSingle|read_single}} fills {{Roles|roles|roles}}. Delete removes the user and the junction; the role row stays.

::: dialects
```csharp
using Backend.Types.Datasource;

dynamic ds = Datasource.Default;

Role admin = await ds.Roles.Create(new Role { Name = "admin" });
User created = await ds.Users.Create(new User
{
    Username = "ada",
    IsEnabled = true,
    Roles = [admin],
});
User? loaded = await ds.Users.ReadSingle();
Response deleted = await ds.Users.Delete(created);
```
```rust
use datasources::{default, encode_rows, Response, Row, Value};

let ds = default()?;
let roles = ds.as_ref().roles();
let mut admin = Row::new();
admin.insert("name".into(), Value::from("admin"));
let admin = roles.create(&mut admin).await?;
let users = ds.as_ref().users();
let mut created = Row::new();
created.insert("username".into(), Value::from("ada"));
created.insert("is_enabled".into(), Value::from(true));
created.insert("roles".into(), encode_rows(&[admin]));
let created = users.create(&mut created).await?;
let loaded = users.read_single(None, None, None).await?;
let deleted: Response = users.delete(&created, None).await?;
```
```typescript
import { Datasource } from "@deterministic-code/datasources";

const ds = Datasource.default;

const admin = await ds.roles.create({ id: 0, name: "admin" });
const created = await ds.users.create({
  id: 0,
  username: "ada",
  isEnabled: true,
  roles: [admin],
});
const loaded = await ds.users.readSingle();
const deleted = await ds.users.delete(created);
```
:::

## Legacy tables

When `datasource.yaml` is omitted, generate maps a plural snake table and snake columns. An explicit `datasource.yaml` still wins. `mapping` on a type is the stored table. `mapping` on a field is the stored column. `is_unique` writes a unique index.

The type stays `user`. The stored table is `OldUsersTbl`. `Username` is unique and stored as `LoginNm`.

```yaml
version: 1.0.0
types:
  - user:
      tags:
        - datasource_type
      fields:
        - id:
            type: integer
            is_id: true
        - username:
            type: string
            size: 128
        - is_enabled:
            type: boolean
```

```yaml
version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type"
types:
  - user:
      mapping: OldUsersTbl
      fields:
        - id:
            mapping: UsrID
        - username:
            is_unique: true
            mapping: LoginNm
        - is_enabled:
            mapping: ActvFlg
```

::: dialects
```csharp
npx @deterministic-code/datasources-cli generate all --dialect csharp
```
```rust
npx @deterministic-code/datasources-cli generate all --dialect rust
```
```typescript
npx @deterministic-code/datasources-cli generate all --dialect typescript
```
:::

`generate all` writes the SQL migrations and runs migrate-up against `DATASOURCE_URL`. `--no-migrations` skips the files. `--no-auto-migrate-up` skips applying them. See [Migrations](./cli.md#migrations) to write, apply, or roll back a migration on its own.

The generated repository maps those stored names. The CRUD call still uses {{Username|username|username}}.

::: dialects
```csharp
using Backend.Types.Datasource;

dynamic ds = Datasource.Default;

User created = await ds.Users.Create(new User { Username = "ada", IsEnabled = true });
User? loaded = await ds.Users.ReadSingle();
created.Username = "ada-v2";
Response updated = await ds.Users.Update(created);
Response deleted = await ds.Users.Delete(created);
```
```rust
use datasources::{default, Response, Row, Value};

let ds = default()?;
let users = ds.as_ref().users();
let mut created = Row::new();
created.insert("username".into(), Value::from("ada"));
created.insert("is_enabled".into(), Value::from(true));
let mut created = users.create(&mut created).await?;
let loaded = users.read_single(None, None, None).await?;
created.insert("username".into(), Value::from("ada-v2"));
let updated: Response = users.update(&created, None).await?;
let deleted: Response = users.delete(&created, None).await?;
```
```typescript
import { Datasource } from "@deterministic-code/datasources";

const ds = Datasource.default;

const created = await ds.users.create({ id: 0, username: "ada", isEnabled: true });
const loaded = await ds.users.readSingle();
created.username = "ada-v2";
const updated = await ds.users.update(created);
const deleted = await ds.users.delete(created);
```
:::

## Seeds

Lookup rows live in `datasource_seeds.yaml`, beside `types.yaml` (default `deterministic/datasource_seeds.yaml`). The key under `seeds` is the type name. Each row key is `id` plus a number (`id1`, `id2`). That number is the inserted primary key. The cells are that type's field names. Leave `id` out of the row. A cell is a string, number, boolean, or null.

```yaml
version: 1.0.0
seeds:
  - gender:
      - id1:
          name: Male
      - id2:
          name: Female
```

`includes: - file:` pulls in another seed document. Every included `seeds` list combines with this file (includes first, this document last). There is no `types: { filter }` on seeds.

```yaml
version: 1.0.0
includes:
  - file: genders.yaml
seeds:
  - phone_type:
      - id1:
          name: Mobile
```

`gender` stays the type name when the stored table is `genders`. A mapped column stays the field name here (`email` stored as `email_address` is still `email`). A foreign key is the other row's number (`owner_id: 1` for that type's `id1`). An integer id is that number. A string id is those digits. A uuid id and a field named `uuid` are filled from the type name and the number; leave `uuid` out of the row.

Once any version diff exists, `generate all` reads seed rows from those snapshots. Run `version` after editing the file. The next migration inserts each `idN` that was not in an earlier snapshot of that module. An `idN` already snapshotted stays as inserted: editing its cells or deleting the key leaves the row.

```sh
npx @deterministic-code/datasources-cli version
npx @deterministic-code/datasources-cli generate all --dialect typescript
```
