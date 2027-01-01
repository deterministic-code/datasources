<!-- Generated from docs/. Edit the markdown in docs/ and run npm run docs:skill. -->

# CRUD service methods

Write `deterministic/services.yaml`. Each entry is a map keyed by the plural name (`contacts`). Tag it `crud_service`. `types` is the bound datasource type. A `crud_service` names methods with a grammar. Generate turns each name into a [SelectStatement](select-statement.md), [UpdateStatement](update-statement.md), or [DeleteStatement](delete-statement.md), and a method on the service class.

```yaml
version: 1.0.0
services:
  - contacts:
      tags: [crud_service]
      types: [contact]
      methods:
        - create:
            input: contact_create
            output: contact
            options:
              - name: create_model
                value: contact_create
        - get_by_email:
            input: string
            output: contact[]
        - update_by:
            input: contact
            output: contact
            options:
              - name: optimistic_concurrency
                value: version
```

`includes: - file:` pulls in another services document. Every included `services` list combines with this file (includes first, this document last). A service name declared twice fails generate. A missing included file fails generate.

```yaml
version: 1.0.0
includes:
  - file: games_services.yaml
  - file: identity_services.yaml
services: []
```

`version` snapshots YAML in the deterministic project. An included file belongs to its module chain under `versions/<module>/`, or to the flat `version-*` chain when that legacy layout is already present. Module services live in `<module>_services.yaml` or `<module>/services.yaml`. Editing either writes the next diff for that chain.

The bound type is the first name in `types`. Method `input` and `output` must match the parameters and return type the grammar implies. `options` is a list of `{ name, value }` strings. A missing list is empty. Duplicate `name` values fail generate.

After you change `services.yaml`, a file it includes, or a `create_input` view on `types.yaml`, snapshot then generate:

```sh
npx @deterministic-code/datasources-cli version
npx @deterministic-code/datasources-cli generate all --dialect csharp
```

`generate all` writes types, repositories, and services. `generate services` writes only the service classes under `<output>/services/` (`ContactsService.cs`, `contactsService.ts`, `contacts_service.rs`):

```sh
npx @deterministic-code/datasources-cli generate services --dialect csharp
```

Pass `--dialect typescript` or `rust` for those languages. Do not hand-write a file under `generated/`. When `create` is in the methods list, add the `create_input` view on `types.yaml` first (see Create).

## Create

`create` is opt-in. It needs an option `name: create_model` whose `value` is a `view_type` tagged `create_input` that inherits the bound datasource type:

```yaml
- contact:
    tags: [datasource_type]
    inherits: base
    fields: ...
- contact_create:
    tags: [view_type, create_input]
    inherits: contact
    remove_fields:
      - id
      - version
```

The view is type-only. Generate emits a flat class of the inherited columns after `remove_fields`. Identity and `include_in_create: false` columns (`uuid`, `created`, `updated`, `version` when those flags are set) stay off the insert list and are not copied from the view. The service maps remaining view fields onto a new bound entity and calls `Create` / `create` / `create`. Generated defaults stay on the datasource type. Per-engine `CreateProperties` decide whether SQLite inserts them or MySQL leaves them to the SQL default. A `create_model` option on any other method fails generate.

## Grammar

Segments join with `_and_`. `id` expands to the type's identity columns (`is_id`, `ids`, or a `set` id), not a coincidental field named `id`. Operators use the longest matching prefix:

| Prefix | Cmp |
| --- | --- |
| `greater_than_or_equal_` | ge |
| `greater_than_` | gt |
| `less_than_or_equal_` | le |
| `less_than_` | lt |
| `not_equal_` | ne |
| *(none)* | eq |

`get_` returns a list. `get_single_` returns one row (`Limit = 1`). Trailing `_order_by_<field>_asc` or `_desc` appends [OrderBy](select-statement.md) (repeatable). `update_…` and `delete_…` reject `_order_by_`.

## Method name to statement

Contact unless noted. Fields are persisted columns. Where uses `Cmp` names (`eq`, `gt`, …). `update_by` / `delete_by` with no predicate pass the whole `item`.

| Method | Statement | Where / SET / extra |
| --- | --- | --- |
| `create` | repository Create | map `create_input` view onto the bound type |
| `get_by_id` | Select | `Id` eq (int id; string key on `legacy_contact`; `TenantId` and `Id` on composite `membership`) |
| `get_by_email` | Select | `Email` eq |
| `get_single_by_guid` | Select | `Guid` eq, `Limit = 1` |
| `get_by_name_and_last_name_order_by_name_desc` | Select | `Name` eq and `LastName` eq, `OrderBy.Desc("Name")` |
| `get_by_name_order_by_name_asc_order_by_age_desc` | Select | `Name` eq, `OrderBy.Asc("Name")` then `Desc("Age")` |
| `get_by_greater_than_age` | Select | `Age` gt (also `less_than`, `greater_than_or_equal`, `less_than_or_equal`, `not_equal`) |
| `get_username_by_id` | Select | Fields `Username`, `Id` eq |
| `get_single_username_by_id` | Select | Fields `Username`, `Id` eq, `Limit = 1` |
| `update_by` | Update | item keyed. When a method option `name` is `optimistic_concurrency`, `value` is the token field and the write is `WHERE` identity and that token. An integer token is incremented. The repository call passes [CRUDWriteOptions](crud-repository.md#crudwriteoptions) with `requireOneRow`. `rowsAffected` other than 1 throws. |
| `delete_by` | Delete | item keyed. Same token `WHERE` as `update_by`, without incrementing. |
| `update_by_email` | Update | SET writable columns except `Email`; `Email` eq |
| `update_set_username_last_name_by_email` | Update | SET `Username`, `LastName`; `Email` eq |
| `delete_by_email` | Delete | `Email` eq |
| `delete_by_greater_than_age` | Delete | `Age` gt |
| `delete_by_name_and_last_name` | Delete | `Name` eq and `LastName` eq |
| `get_max_by_age_by_name` | Select | Fields `Name`, `Aggregate.Max("Age")`, `GroupBy` `Name` |
| `get_max_by_age_by_greater_than_age` | Select | `Aggregate.Max("Age")`, `Age` gt, `Limit = 1` |
| `get_sum_by_age_by_greater_than_age` | Select | `Aggregate.Sum("Age")`, `Age` gt, `Limit = 1` |
| `get_count_by_greater_than_age` | Select | `Aggregate.Count("*")`, `Age` gt, `Limit = 1` |
| `get_min_by_age_by_name` | Select | Fields `Name`, `Aggregate.Min("Age")`, `GroupBy` `Name` |

A bare field after an aggregate measure is `GroupBy`. An operator atom is Where. `get_count_by_…` has no measure field.

Unknown fields, unknown operator fragments (`greater_then_age`), unknown order directions, `update_…_order_by_…`, `get_max` without a measure, and YAML `input`/`output` that do not match the grammar fail generate.

## Method interface

Set columns are parameters first, then the predicate. Bare `update_by` and `delete_by` take `item`. C# is the reference.

#### C#

```csharp
public async Task<Contact> Create(ContactCreate input)
public async Task<IReadOnlyList<Contact>> GetById(long Id)
public async Task<IReadOnlyList<Contact>> GetByEmail(string Email)
public async Task<Contact?> GetSingleByGuid(Guid Guid)
public async Task<IReadOnlyList<string>> GetUsernameById(long Id)
public async Task<string?> GetSingleUsernameById(long Id)
public async Task<Response> UpdateBy(Contact item)
public async Task<Response> DeleteBy(Contact item)
public async Task<Response> UpdateByEmail(Guid Guid, string Name, string LastName, string Username, long Age, string Email)
public async Task<Response> UpdateSetUsernameLastNameByEmail(string Username, string LastName, string Email)
public async Task<long> GetCountByGreaterThanAge(long Age)
public async Task<IReadOnlyList<Contact>> GetMaxByAgeByName()
```

#### TypeScript

```typescript
async create(input: ContactCreate): Promise<Contact>
async get_by_id(id: number): Promise<Contact[]>
async get_by_email(email: string): Promise<Contact[]>
async get_single_by_guid(guid: uuid): Promise<Contact | undefined>
async get_username_by_id(id: number): Promise<string[]>
async get_single_username_by_id(id: number): Promise<string | undefined>
async update_by(item: Contact): Promise<Response>
async delete_by(item: Contact): Promise<Response>
async update_by_email(guid: uuid, name: string, lastName: string, username: string, age: number, email: string): Promise<Response>
async update_set_username_last_name_by_email(username: string, lastName: string, email: string): Promise<Response>
async get_count_by_greater_than_age(age: number): Promise<number>
async get_max_by_age_by_name(): Promise<Contact[]>
```

#### Rust

```rust
pub async fn create(&self, input: ContactCreate) -> Result<Contact>
pub async fn get_by_id(&self, id: i32) -> Result<Vec<Contact>>
pub async fn get_by_email(&self, email: String) -> Result<Vec<Contact>>
pub async fn get_single_by_guid(&self, guid: Uuid) -> Result<Option<Contact>>
pub async fn get_username_by_id(&self, id: i32) -> Result<Vec<String>>
pub async fn get_single_username_by_id(&self, id: i32) -> Result<Option<String>>
pub async fn update_by(&self, item: Contact) -> Result<Response>
pub async fn delete_by(&self, item: Contact) -> Result<Response>
pub async fn update_by_email(&self, guid: Uuid, name: String, last_name: String, username: String, age: i32, email: String) -> Result<Response>
pub async fn update_set_username_last_name_by_email(&self, username: String, last_name: String, email: String) -> Result<Response>
pub async fn get_count_by_greater_than_age(&self, age: i32) -> Result<i32>
pub async fn get_max_by_age_by_name(&self) -> Result<Vec<Contact>>
```

A list get returns `IReadOnlyList<T>`. `get_single_` returns `T?`. A field projection returns that native type (list or optional). A scalar aggregate (`count`, `sum`, `min`, `max` without `GroupBy`) returns the measure type (`count` is integer). A grouped aggregate returns `IReadOnlyList<Contact>`. `create` returns the bound type. Update and delete return `Response`.

## Stored procedures

`datasource.use_stored_procedures: true` keeps the same Select / Update / Delete as the routine body. The generated method calls [ExecuteStoredProcedureStatement](other-statements.md) named `contacts_<method>` (`contacts_get_by_id`, `contacts_update_by_email`) instead of constructing the inline statement.
