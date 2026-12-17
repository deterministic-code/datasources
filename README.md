<!-- Generated from docs/. Edit the markdown in docs/ and run npm run docs:readme. -->

# Datasources

[![ci](https://github.com/deterministic-code/datasources/actions/workflows/ci.yml/badge.svg)](https://github.com/deterministic-code/datasources/actions/workflows/ci.yml)

Datasources is a data-access and object-relational mapper library. It aims for parity across [Languages and Datasource Providers](#languages-and-datasource-providers).

The [Feature Stack:](#feature-stack) starts with commands, connections, and object mapping. Higher up, the API is more opinionated. Types and repositories are generated from a Types Specification, which can be the source of truth for the datasource schema and the generated code. The specification describes unions and inherited types. A type may contain referenced lists and dictionaries, and those references are generated as enriched repositories.

Thus, due to the well-defined [Feature stack](#feature-stack), the library can be used as a high-level repository builder or as a micro-ORM, alike.

The specification is declarative, so it suits generation by AI agents. Progressive skills keep that generation economical and repeatable. They use fewer tokens, and they keep generated code and mappings constant and deterministic. The library was written so TypeScript could be translated to Rust, and so data-access code written by an agent would remain coherent as an application scales.

<div class="quick-start">

[Quick Start](#quick-start)

[Install skill](#installing-the-skill)

</div>

## Quick Start

### Installing the skill

```sh
npx skills add deterministic-code/datasources
```

### Installation from source

##### TypeScript

```typescript
npm install @deterministic-code/datasources
```

##### C#

```csharp
dotnet add package Datasources
```

##### Rust

```rust
cargo add datasources
```

### Setup

**Prompt**

```
Run setup and add sqlite and postgres for csharp and rust
```

The skill runs the CLI. `setup` writes `.env` and installs the requested datasources for each language.

```sh
npx @deterministic-code/datasources-cli setup --yes --languages csharp rust --datasources sqlite postgres
```

Run interactive setup when you want prompts instead of `--yes`.

```sh
npx @deterministic-code/datasources-cli setup
```

### Generating code from specification

**Prompt**

```
Generate all types, repositories, and SQL for csharp, rust, and typescript
```

A Types Specification is the `deterministic` directory. `types.yaml` lists each entity. Tag a type `datasource_type` when it is a table.

```yaml
version: 1.0.0
types:
  - item:
      tags:
        - datasource_type
      fields:
        - id:
            type: integer
            is_id: true
        - name:
            type: string
            size: 128
```

`generate all` writes types and repositories under `./generated` and SQL migrations under `sql/<dialect>/migrations`, then runs migrate-up. The default input directory is `./deterministic`. See [Migrating](#migrating).

##### C#

```csharp
npx @deterministic-code/datasources-cli generate all --dialect csharp
```

##### Rust

```rust
npx @deterministic-code/datasources-cli generate all --dialect rust
```

##### TypeScript

```typescript
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

See [Generate](docs/cli.md#generate). Walkthroughs for a User, an enriched users-and-roles spec, and a legacy table mapping are on [Repository Generation](#repository-generation).

### Migrating

**Prompt**

```
Create migrations and migrate up for sqlite
```

`generate all` writes SQL migrations under `sql/<dialect>/migrations` and runs migrate-up. The connection is `PROVIDER` and `DATASOURCE_URL` from `.env`. Process env overrides the file. An in-memory `DATASOURCE_URL` skips migrate-up.

```sh
PROVIDER=sqlite
DATASOURCE_URL=sqlite:///./app.sqlite
```

```sh
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

`--no-migrations` skips writing the migration files. `--no-auto-migrate-up` skips migrate-up. `--dry-run` prints the migrate-up command and leaves the migration files unwritten.

```sh
npx @deterministic-code/datasources-cli generate all --dialect typescript --no-migrations
npx @deterministic-code/datasources-cli generate all --dialect typescript --no-auto-migrate-up
```

See [Migrations](docs/cli.md#migrations).

### Adding migrations manually

`migrations create` writes the same SQL files as `generate all` and leaves the database unchanged. `migrate-up` applies every pending file. `migrate-down` rolls one step back and needs the token it prints, passed as `--confirm`.

```sh
npx @deterministic-code/datasources-cli migrations create
npx --yes --package @deterministic-code/migraters migrate-up --provider sqlite --connection ./app.sqlite
npx --yes --package @deterministic-code/migraters migrate-down --provider sqlite --connection ./app.sqlite --confirm TOKEN
```

Add a migration that generate keeps. Put an up file and a down file under `deterministic/custom/<dialect>/`. The file name is `<order>_<name>_<up|down>.sql`. `order` is 1–999. `name` starts with a letter or digit. The next `generate all` copies the pair as `<order>_up_custom_<order>_<name>_<up|down>.sql` into `sql/<dialect>/migrations` and runs migrate-up. Order N runs after generated migration N (`0001_initial`, `000N_up`, `000N_stored_procedures`) and before N+1, so a seed can use `0001` when the schema is `0001_initial`.

```text
deterministic/custom/sqlite/0001_add_notes_up.sql
deterministic/custom/sqlite/0001_add_notes_down.sql
```

Scaffold an empty pair in the migrations directory with migraters:

```sh
npx --yes --package @deterministic-code/migraters migrate-create --provider sqlite --name add_notes
```

### Using the generated code

`setup` and `generate` wire the generated registry so `Datasource.Default` / `Datasource.default` / `default()` binds `Items` / `items` / `items()`. `Create` / `create` / `create` returns that entity. `ReadSingle` / `readSingle` / `read_single` returns the same entity.

##### C#

```csharp
using Backend.Types.Datasource;

dynamic ds = Datasource.Default;

Item created = await ds.Items.Create(new Item { Name = "Ada" });
Item? loaded = await ds.Items.ReadSingle();
created.Name = "Ada Lovelace";
Response updated = await ds.Items.Update(created);
Response deleted = await ds.Items.Delete(created);
```

##### Rust

```rust
use datasources::{default, Response, Row, Value};

let ds = default()?;
let items = ds.as_ref().items();
let mut created = Row::new();
created.insert("name".into(), Value::from("Ada"));
let mut created = items.create(&mut created).await?;
let loaded = items.read_single(None, None, None).await?;
created.insert("name".into(), Value::from("Ada Lovelace"));
let updated: Response = items.update(&created, None).await?;
let deleted: Response = items.delete(&created, None).await?;
```

##### TypeScript

```typescript
import { Datasource } from "@deterministic-code/datasources";

const ds = Datasource.default;

const created = await ds.items.create({ id: 0, name: "Ada" });
const loaded = await ds.items.readSingle();
created.name = "Ada Lovelace";
const updated = await ds.items.update(created);
const deleted = await ds.items.delete(created);
```

See [Datasource](docs/sections/datasource.md#create-using-dynamic-after-register).

### Running a simple read command

Start with `createCommand` and `executeReader`. The connection must be open.

##### C#

```csharp
var ds = Datasource.Default;
var connection = await ds.CreateConnection();
await connection.Open();

var command = await ds.CreateCommand(connection);
var reader = await command.ExecuteReader(
    "SELECT id, name FROM item WHERE id = $id",
    [new Parameter("id", 1)]);
while (await reader.Next())
    Console.WriteLine(reader.Current);
```

##### Rust

```rust
use datasources::{default, Parameter};

let ds = default()?;
let connection = ds.create_connection().await?;
connection.open().await?;

let command = ds.create_command(Some(connection)).await?;
let reader = command
    .execute_reader("SELECT id, name FROM item WHERE id = $id", Some(&[Parameter::new("id", 1)]))
    .await?;
while reader.next().await? {
    println!("{:?}", reader.current());
}
```

##### TypeScript

```typescript
import { Datasource } from "@deterministic-code/datasources";

const ds = Datasource.default;
const connection = await ds.createConnection();
await connection.open();

const command = await ds.createCommand(connection);
const reader = await command.executeReader("SELECT id, name FROM item WHERE id = $id", [
  { name: "id", value: 1 },
]);
while (await reader.next()) console.log(reader.current);
```

See [Command](docs/sections/command.md) for middleware and `execute`.

### Create and using an Enriched Repository

A `CRUDRepository` fills related fields after `read` once enrichments are registered. When the related repository is also a CRUD repository, nested `List` children are written on create / update / delete. A readonly repository only fills.

##### C#

```csharp
var contacts = new CRUDRepository<Contact>(connection);
contacts.AddEnriched(new("contact_type_name", "contact_type_id", "id", "name"), types);
contacts.AddEnriched(new("addresses", "id", "contact_id", Type: EnrichmentPropertyType.List), addresses);

var loaded = await contacts.ReadSingle(new Where(new Operator.Equals("id", 10)));
await contacts.Create(new Contact { first_name = "Ada", addresses = [new Address { line1 = "1 Main" }] });
```

##### Rust

```rust
let mut contacts = CRUDRepository::from_type::<Contact>(connection)?;
contacts
    .add_enriched(Enrichment::new("contact_type_name", "contact_type_id", "id", Some("name".into()), EnrichmentPropertyType::Object), types, None)
    .add_enriched(Enrichment::new("addresses", "id", "contact_id", None, EnrichmentPropertyType::List), addresses, None);

let loaded = contacts.read_single(Some(&Where::new(Operator::equals("id", 10))), None).await?;
contacts.create(contact).await?;
```

##### TypeScript

```typescript
const contacts = new CRUDRepository(Contact, connection);
contacts.addEnriched({ destinationProperty: "contact_type_name", sourceProperty: "contact_type_id", relatedKey: "id", relatedProperty: "name" }, types);
contacts.addEnriched({ destinationProperty: "addresses", sourceProperty: "id", relatedKey: "contact_id", type: "list" }, addresses);

const loaded = await contacts.readSingle(new Where(new Operator.Equals("id", 10)));
await contacts.create({ first_name: "Ada", addresses: [{ line1: "1 Main" }] });
```

See [Repositories](docs/sections/repository.md) for readonly, CRUD, and bulk.

### Mappers

`TransformMapper` reshapes an already-converted object. Repository read is convert, then map.

##### C#

```csharp
var mapper = new TransformMapper<Nested, Flat>(
    n => new Flat { UserId = n.User.Id, UserName = n.User.Name },
    f => new Nested { User = new User { Id = f.UserId, Name = f.UserName } });
var flat = mapper.Map(nested);
var back = mapper.ReverseMap(flat);
```

##### Rust

```rust
let mapper = TransformMapper::new(
    |n: Nested| Flat { user_id: n.user.id, user_name: n.user.name },
    |f: Flat| Nested { user: User { id: f.user_id, name: f.user_name } },
);
let flat = mapper.map(nested);
let back = mapper.reverse_map(flat);
```

##### TypeScript

```typescript
const mapper = new TransformMapper<Nested, Flat>(
  (n) => ({ userId: n.user.id, userName: n.user.name }),
  (f) => ({ user: { id: f.userId, name: f.userName } }),
);
const flat = mapper.map(nested);
const back = mapper.reverseMap(flat);
```

See [Mappers](docs/sections/mappers.md) for `TransformMapper`, `FlatToNestedMapper`, and [DictionaryMapper](docs/sections/dictionary-mapper.md).

### Type Converters

`TypeConverter` is only `Convert` / `convert` / `convert` and `ReverseConvert` / `reverseConvert` / `reverse_convert`. Attach field converters on `MetaDataRowTypeConverter` when the native provider cannot map the type.

##### C#

```csharp
sealed class FlagConverter : TypeConverter<Value, Value>
{
    public override Value Convert(Value from) => from.ToObject() is long n && n == 1;
    public override Value ReverseConvert(Value to) => to;
}

var rows = new MetaDataRowTypeConverter<Item>(fields: new Dictionary<string, TypeConverter<Value, Value>>
{
    ["flag"] = new FlagConverter()
});
var item = rows.Convert(row);
```

##### Rust

```rust
struct FlagConverter;
impl TypeConverter<Value, Value> for FlagConverter {
    fn convert(&self, from: &Value) -> Result<Value> {
        Ok(match from {
            Value::Int(n) => Value::Bool(*n == 1),
            other => other.clone(),
        })
    }
    fn reverse_convert(&self, to: &Value) -> Result<Value> {
        Ok(to.clone())
    }
}

let rows = MetaDataRowTypeConverter::new(vec!["flag".into()]).with_fields(HashMap::from([(
    "flag".into(),
    Arc::new(FlagConverter) as Arc<dyn TypeConverter<Value, Value>>,
)]));
let item = rows.convert(&row)?;
```

##### TypeScript

```typescript
class FlagConverter extends TypeConverter {
  convert = (value: Value): Value => value === 1;
  reverseConvert = (value: Value): Value => value;
}

const rows = new MetaDataRowTypeConverter({ flag: new FlagConverter() });
const item = rows.convert(row);
```

See [Type Converters](docs/sections/type-converters.md).

### Samples

[Contacts CLI](docs/quickstarts/contacts-cli.md) copies a generated contacts app, then setup, generate, build, and run.

## Using the skill

### Run setup and add providers

**Prompt**

```
Run setup and add sqlite and postgres for csharp and rust
```

**Expected**

```sh
npx @deterministic-code/datasources-cli setup --yes --languages csharp rust --datasources sqlite postgres
```

## Example prompts

### Generate a user repository

**Prompt**

```
Generate a user with field id: username, is_enabled in types.yaml and generate repositories for csharp
```

**Expected**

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

```sh
npx @deterministic-code/datasources-cli generate all --dialect csharp
```

```csharp
using Backend.Types.Datasource;

dynamic ds = Datasource.Default;

User created = await ds.Users.Create(new User { Username = "ada", IsEnabled = true });
User? loaded = await ds.Users.ReadSingle();
created.Username = "ada-v2";
Response updated = await ds.Users.Update(created);
Response deleted = await ds.Users.Delete(created);
```

### Generate users and roles

**Prompt**

```
The same `user` table, plus `role` and a `user_role` junction tagged `many_to_many`, with a `roles` list on `user`. Generate TypeScript and create a user that has a role.
```

**Expected**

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

```sh
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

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

### Generate a category tree and node graph

**Prompt**

```
Author a category tree and a node graph in types.yaml and generate repositories for csharp.
```

**Expected**

```yaml
version: 1.0.0
types:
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

```sh
npx @deterministic-code/datasources-cli generate all --dialect csharp
```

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

### Run native SQL

**Prompt**

```
Insert an item and read it back with a command and SQL text. Do not use a repository.
```

**Expected**

```csharp
sealed class Item
{
    public long id { get; set; }
    public string name { get; set; } = "";
}

var ds = Datasource.Default;
await using var connection = await ds.CreateConnection();
await connection.Open();
var command = connection.CreateCommand();
await command.Execute(
    Native.N("INSERT INTO items (id, name) VALUES ($id, $name)"),
    [new Parameter("id", 1), new Parameter("name", "a")]);
var converter = new MetaDataRowTypeConverter<Item>();
await using var createdReader = await command.ExecuteReader(
    Native.N("SELECT id, name FROM items WHERE id = $id"),
    [new Parameter("id", 1)]);
var created = await createdReader.Read().Select(row => converter.Convert(row)).ToListAsync();
```

### Map a flat row into nested contacts

**Prompt**

```
Read users with a command, convert each row, then build a `contacts` list from `contact_name1` and `contact_name2`.
```

**Expected**

```csharp
record User
{
    public int id { get; set; }
    public string username { get; set; } = "";
    public string email { get; set; } = "";
    public string contact_name1 { get; set; } = "";
    public string contact_name2 { get; set; } = "";
    public List<Contact> contacts { get; set; } = [];

    public record Contact
    {
        public string name { get; set; } = "";
    }
}

var ds = Datasource.Default;
var command = await ds.CreateCommand();
await using var reader = await command.ExecuteReader(
    "SELECT contact_name1, contact_name2, email, id, username FROM users");
var converter = new MetaDataRowTypeConverter<User>();
TransformMapper<User, User> UserContactsMapper() =>
    new(
        row =>
        {
            row.contacts =
            [
                new User.Contact { name = row.contact_name1 },
                new User.Contact { name = row.contact_name2 }
            ];
            return row;
        },
        user =>
        {
            user.contact_name1 = user.contacts.ElementAtOrDefault(0)?.name ?? "";
            user.contact_name2 = user.contacts.ElementAtOrDefault(1)?.name ?? "";
            return user;
        });
var mapper = UserContactsMapper();
var users = await reader.Read().Select(row => mapper.Map(converter.Convert(row))).ToListAsync();
```

### Select a contact and its type

**Prompt**

```
Write a `SelectStatement` for `Contact.FirstName` and `ContactType.Name`, inner-joining `Contact` to `ContactType` on `Contact.ContactTypeId` = `ContactType.Id`.
```

**Expected**

```csharp
new SelectStatement(new()
{
    Table = "Contact",
    Fields = ["Contact.FirstName", "ContactType.Name"],
    Aliases = ["FirstName", "ContactTypeName"],
    Joins = [Join.Inner("ContactType", "Contact.ContactTypeId", "ContactType.Id")],
});
```

### Map a legacy table and a unique key

**Prompt**

```
The type stays `user`, but the stored table is `OldUsersTbl`. `username` is unique and stored as `LoginNm`, `id` as `UsrID`, and `is_enabled` as `ActvFlg`. Add `datasource.yaml` mappings and generate.
```

**Expected**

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

```sh
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

```csharp
using Backend.Types.Datasource;

dynamic ds = Datasource.Default;

User created = await ds.Users.Create(new User { Username = "ada", IsEnabled = true });
User? loaded = await ds.Users.ReadSingle();
created.Username = "ada-v2";
Response updated = await ds.Users.Update(created);
Response deleted = await ds.Users.Delete(created);
```

### Create datasource seeds

**Prompt**

```
Add `datasource_seeds.yaml` that seeds `gender` with Male as `id1` and Female as `id2`. Snapshot the spec, then generate for typescript.
```

**Expected**

```yaml
version: 1.0.0
seeds:
  - gender:
      - id1:
          name: Male
      - id2:
          name: Female
```

```sh
npx @deterministic-code/datasources-cli version
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

### Add a read method that joins tables

**Prompt**

```
Add a read method that joins Game, GameParent, GameCategory, and Category into one GameSummary, with categories nested on the game. One endpoint instead of several calls.
```

**Expected**

One `SelectStatement` with joins. Fold the flat rows with `NestedToObjectEnrichmentStrategy`. Do not group the rows by hand. Fields are paths. Aliases are the parallel list. A field that contains `AS` is rejected.

```typescript
const ENTITIES = [["Game", "games"], ["GameParent", "game_parents"], ["PuzzleGame", "puzzle_games"],
                  ["Resource", "resources"], ["GameCategory", "game_categories"], ["Category", "categories"]]
const PROPERTIES = [["gameParentId", "game_parent_id"], ["gameId", "game_id"], ["imageId", "image_id"],
                    ["categoryId", "category_id"], ["isDeleted", "is_deleted"], ["isEnabled", "is_enabled"]]

const joined = new SelectStatement({
  table: "Game",
  fields: ["Game.id", "Game.name", "GameParent.name", "Resource.location", "GameCategory.categoryId", "Category.name"],
  aliases: ["id", "name", "parentName", "imageLocation", "categoryId", "categoryName"],
  joins: [
    Join.inner("GameParent", "GameParent.id", "Game.gameParentId"),
    Join.left("GameCategory", "GameCategory.gameId", "Game.id"),
    Join.left("Category", "Category.id", "GameCategory.categoryId"),
  ],
  orderBy: [OrderBy.asc("Game.id"), OrderBy.asc("GameCategory.categoryId")],
})

class GameSummariesService extends ReadonlyRepository<GameSummary> {
  constructor(connection: IConnection) {
    super(connection, { type: GameSummary, entity: "Game",
      entityMapper: new DictionaryMapper(ENTITIES), propertyMappings: new DictionaryMapper(PROPERTIES) })
    this.addEnriched(
      { destinationProperty: "categories", sourceProperty: "id", relatedKey: "categoryId", type: "list" }, this,
      new NestedToObjectEnrichmentStrategy<GameSummary & { imageId: number | null }>({ key: "id", fields: {
        id: "id", name: "name", parentName: "parentName", thumbnailLocation: "imageLocation",
        categories: { key: "categoryId", fields: { id: "categoryId", name: "categoryName" } } } }))
  }
  override read() { return super.read(joined) }
}
```

Open the connection with `await ds.createConnection()` in TypeScript, `CreateConnection()` in C#, and `ds.bind_connection(None)` in Rust.

C# is the same shape: `Aliases = [...]`, `new Join(JoinKind.Left, ...)`, `new NestedToObjectEnrichmentStrategy<T>(new TypeMap { Key, Fields })`, and `OrderBy = [OrderBy.Asc(...)]`. Extra join columns that the generated view lacks go on a private subclass used as the row type.

Rust uses the same statement (`aliases: &[Some("id"), ...]`, `OrderBy::asc`). `NestedToObjectEnrichmentStrategy` returns a nested group as one text string, so group the rows by hand in Rust.

Property mappings stay plain column names. Mapping `gameId` to `games.id` qualifies every path that uses it and can emit `JOIN ... ON games.id = games.id`. A where on a joined column names the parameter `$games.is_deleted`, and sqlite fails with `near "."`. Filter that column in code. A join matches two columns, so a computed key such as `name + '_thumbnail'` is a second read filled in code. A view with no table has no generated repository; build the `ReadonlyRepository` yourself, and the view needs `is_id: true`.

Print the SQL with `repo.addMiddleware({ beforeCommand: (t) => console.log(t), afterCommand: () => {} })`. Both functions are required. Compare the new endpoint with the existing one row by row, and check that categories are non-empty. A scratch script with top-level await under tsx needs the `.mts` extension.

## Features

Parity across C#, Rust, and TypeScript. Standard modules first; opinionated repositories above them.

### Feature stack

| Feature | C# | Rust | TypeScript |
| --- | :---: | :---: | :---: |
| [Repository Generation](#repository-generation) | ✅ | ✅ | ✅ |
| [CRUD Service Methods](docs/crud-service-methods.md) | ✅ | ✅ | ✅ |
| [Datasource Factory](docs/sections/datasource-factory.md) | ✅ | ✅ | ✅ |
| [Datasource](docs/sections/datasource.md) | ✅ | ✅ | ✅ |
| [Mappers](docs/sections/mappers.md) | ✅ | ✅ | ✅ |
| [Type Converters](docs/sections/type-converters.md) | ✅ | ✅ | ✅ |
| [Connection](docs/sections/connection.md) | ✅ | ✅ | ✅ |
| [Transaction](docs/sections/transaction.md) | ✅ | ✅ | ✅ |
| [Command](docs/sections/command.md) | ✅ | ✅ | ✅ |
| [Reader](docs/sections/reader.md) | ✅ | ✅ | ✅ |
| [Statements](docs/sections/statements.md) | ✅ | ✅ | ✅ |
| [Repositories](docs/sections/repository.md) | ✅ | ✅ | ✅ |
| [Readonly Repository](docs/sections/readonly-repository.md) | ✅ | ✅ | ✅ |
| [CRUD Repository](docs/sections/crud-repository.md) | ✅ | ✅ | ✅ |
| [Bulk Repository](docs/sections/bulk-repository.md) | ✅ | ✅ | ✅ |
| [Repository Factories](docs/sections/repository-factories.md) | ✅ | ✅ | ✅ |

## Repository Generation

`generate all` reads a Types Specification and writes the types, the schema maps, the repositories, CRUD services from `services.yaml`, and SQL for one language. `setup` and `generate` wire the generated registry so `Datasource.Default` / `Datasource.default` / `default()` binds each plural name.

See [Generate](docs/cli.md#generate) for flags and output paths. A `services.yaml` `crud_service` names methods with the [CRUD service methods](docs/crud-service-methods.md) grammar.

### User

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

`generate all` writes the `User` type, the `Users` / `users` / `users()` repository, and SQL.

Rust wrappers generated before CLI 0.1.89 must be regenerated when moving to crate 0.1.87. The older wrappers omit `create_row` / `update_row` / `delete_row`, so child inserts fill `uuid`, `created`, and `version` with type zeros instead of leaving those columns to the database.

Author `readonly_lookup` and `cache_lookup` as `options` on the matching type in `datasource.yaml` (a list of single-key boolean maps). Unknown option names fail generate. `readonly_lookup: true` makes the generated repository read-only. Create, update, and delete stay off that class. Rows for a `datasource_type` with that option come from `datasource_seeds.yaml`, not from repository writes. `cache_lookup: true` compiles those seed rows into the generated repository: `Read` / `read` / `read` and `ReadSingle` / `readSingle` / `read_single` return that list and do not open a command. Those generated `Read` / `read` / `read` methods are the only lookup path; enrichment uses them. Rust's `*_row_repository` for that type returns the generated repository, so a row enrichment of it uses that cache and does not query the table. Parameterless or empty query returns every cached row; a `Where` / `where` / `where` filters the list in memory. `cache_lookup` requires `readonly_lookup: true` and seed rows for that type. `created` / DateAdded and `version` are set on a cached object only when that seed row has those keys. A `readonly_lookup` tag on the type is the same as the option.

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

#### Ignore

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

##### C#

```csharp
npx @deterministic-code/datasources-cli generate all --dialect csharp
```

##### Rust

```rust
npx @deterministic-code/datasources-cli generate all --dialect rust
```

##### TypeScript

```typescript
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

`generate all` writes the SQL migrations and runs migrate-up against `DATASOURCE_URL`. `--no-migrations` skips the files. `--no-auto-migrate-up` skips applying them. See [Migrations](docs/cli.md#migrations) to write, apply, or roll back a migration on its own.

`Create` / `create` / `create` returns that entity. `ReadSingle` / `readSingle` / `read_single` returns the same entity. `Update` and `Delete` return `Response`.

##### C#

```csharp
using Backend.Types.Datasource;

dynamic ds = Datasource.Default;

User created = await ds.Users.Create(new User { Username = "ada", IsEnabled = true });
User? loaded = await ds.Users.ReadSingle();
created.Username = "ada-v2";
Response updated = await ds.Users.Update(created);
Response deleted = await ds.Users.Delete(created);
```

##### Rust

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

##### TypeScript

```typescript
import { Datasource } from "@deterministic-code/datasources";

const ds = Datasource.default;

const created = await ds.users.create({ id: 0, username: "ada", isEnabled: true });
const loaded = await ds.users.readSingle();
created.username = "ada-v2";
const updated = await ds.users.update(created);
const deleted = await ds.users.delete(created);
```

### Nested object on a view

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

### Tree and graph views

A `tree` or `graph` tag on a `view_type` fills nested children on read and writes the same nested object on `Create` / `create` / `create`. The inherited `datasource_type` stays a flat table. `readonly_lookup` on that view does not make the generated class read-only.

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

`generate all` emits `CRUDRepository` / `CRUDRepository` / `CRUDRepository` for the view. Read uses `TreeReadonlyEnrichmentStrategy` / `TreeReadonlyEnrichmentStrategy` / `TreeReadonlyEnrichmentStrategy` or `GraphReadonlyEnrichmentStrategy` / `GraphReadonlyEnrichmentStrategy` / `GraphReadonlyEnrichmentStrategy` with a flat `CRUDRepository` / `CRUDRepository` / `CRUDRepository` via (same mapping, no nested fills). Write uses `TreeCreateEnrichmentStrategy` / `TreeCreateEnrichmentStrategy` / `TreeCreateEnrichmentStrategy` or `GraphCreateEnrichmentStrategy` / `GraphCreateEnrichmentStrategy` / `GraphCreateEnrichmentStrategy`. Create walks nested names parent-first. Tree Create throws `DatasourceException` / `DatasourceError` / `DatasourceError` when a name is already inserted. Graph Create keeps that node and still writes the edge, so a loop is valid.

##### C#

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

##### Rust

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

##### TypeScript

```typescript
await trees.create(categoryTree({
  name: "food",
  children: [categoryTree({ name: "fruit", children: [categoryTree({ name: "apple" })] })],
}));
```

### Users and roles

The same `user` table, plus `role` and a `user_role` junction tagged `many_to_many`. A `roles` list on `user` that references `user_role.user_id` generates a linked enrichment: `AddLinked` / `addLinked` / `add_linked`.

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

##### C#

```csharp
npx @deterministic-code/datasources-cli generate all --dialect csharp
```

##### Rust

```rust
npx @deterministic-code/datasources-cli generate all --dialect rust
```

##### TypeScript

```typescript
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

`generate all` writes the SQL migrations and runs migrate-up against `DATASOURCE_URL`. `--no-migrations` skips the files. `--no-auto-migrate-up` skips applying them. See [Migrations](docs/cli.md#migrations) to write, apply, or roll back a migration on its own.

Create a role, then a user that lists that role. `Create` / `create` / `create` writes the junction row. `ReadSingle` / `readSingle` / `read_single` fills `Roles` / `roles` / `roles`. Delete removes the user and the junction; the role row stays.

##### C#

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

##### Rust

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

##### TypeScript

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

### Legacy tables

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

##### C#

```csharp
npx @deterministic-code/datasources-cli generate all --dialect csharp
```

##### Rust

```rust
npx @deterministic-code/datasources-cli generate all --dialect rust
```

##### TypeScript

```typescript
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

`generate all` writes the SQL migrations and runs migrate-up against `DATASOURCE_URL`. `--no-migrations` skips the files. `--no-auto-migrate-up` skips applying them. See [Migrations](docs/cli.md#migrations) to write, apply, or roll back a migration on its own.

The generated repository maps those stored names. The CRUD call still uses `Username` / `username` / `username`.

##### C#

```csharp
using Backend.Types.Datasource;

dynamic ds = Datasource.Default;

User created = await ds.Users.Create(new User { Username = "ada", IsEnabled = true });
User? loaded = await ds.Users.ReadSingle();
created.Username = "ada-v2";
Response updated = await ds.Users.Update(created);
Response deleted = await ds.Users.Delete(created);
```

##### Rust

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

##### TypeScript

```typescript
import { Datasource } from "@deterministic-code/datasources";

const ds = Datasource.default;

const created = await ds.users.create({ id: 0, username: "ada", isEnabled: true });
const loaded = await ds.users.readSingle();
created.username = "ada-v2";
const updated = await ds.users.update(created);
const deleted = await ds.users.delete(created);
```

### Seeds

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

Once any `version-*/diff.yaml` exists, `generate all` reads seed rows from those snapshots. Run `version` after editing the file. The next migration inserts each `idN` that was not in an earlier snapshot. An `idN` already snapshotted stays as inserted: editing its cells or deleting the key leaves the row.

```sh
npx @deterministic-code/datasources-cli version
npx @deterministic-code/datasources-cli generate all --dialect typescript
```

<!-- Generated from docs/DriverSummary.yaml and docs/DriverConversions.yaml. Run npm run docs:drivers. -->

## Languages and Datasource Providers {#languages}

Pick a language, then a driver. Each driver section lists `Information` / `information` / `information`, Overrides, `TypeConverter` / `typeConverter` / `type_converter`, `RowTypeConverters` / `rowTypeConverters` / `row_type_converters`, and `DefaultValueConverter` / `defaultValueConverter` / `default_value_converter` from that language's `IDriver` / `IDriver` / `Driver`.

<div class="driver-header">
  <a class="driver-tile" href="#csharp">
    <img src="/languages/csharp.svg" alt="" width="48" height="48" />
    <span>C#</span>
  </a>
  <a class="driver-tile" href="#rust">
    <img src="/languages/rust.svg" alt="" width="48" height="48" />
    <span>Rust</span>
  </a>
  <a class="driver-tile" href="#typescript">
    <img src="/languages/typescript.svg" alt="" width="48" height="48" />
    <span>TypeScript</span>
  </a>
</div>

### C# {#csharp}

<a href="#languages" class="driver-back">← Languages and Datasource Providers</a>

Drivers for C#. Click a tile for Information, Overrides, TypeConverter, RowTypeConverters, and DefaultValueConverter from that `IDriver`.

<div class="driver-header">
  <a class="driver-tile" href="#csharp-sqlite">
    <img src="/drivers/sqlite.svg" alt="" width="48" height="48" />
    <span>SQLite</span>
  </a>
  <a class="driver-tile" href="#csharp-mysql">
    <img src="/drivers/mysql.svg" alt="" width="48" height="48" />
    <span>MySQL</span>
  </a>
  <a class="driver-tile" href="#csharp-postgres">
    <img src="/drivers/postgres.svg" alt="" width="48" height="48" />
    <span>PostgreSQL</span>
  </a>
</div>

#### SQLite {#csharp-sqlite}

<a href="#csharp" class="driver-back">← C# drivers</a>

##### Information

- Embedded SQL database for local development and tests.
- Full connection, command, transaction, and repository support.

##### Overrides

- Overrides SelectInsertedIdStatement to SELECT last_insert_rowid() AS {column}
- Overrides CreateTableStatement type mapping (int→INTEGER, bool→BOOLEAN, uuid/string/datetime→TEXT, decimal→NUMERIC, float→REAL, binary→BLOB)

##### TypeConverter

<div class="driver-conversions">

| Type | From | To |
|---|---|---|
| `string` | `string` | `TEXT` |
| `character` | `character` | `TEXT` |
| `integer` | `integer` | `INTEGER` |
| `unsignedinteger` | `unsignedinteger` | `INTEGER` |
| `smallinteger` | `smallinteger` | `INTEGER` |
| `unsignedsmallinteger` | `unsignedsmallinteger` | `INTEGER` |
| `biginteger` | `biginteger` | `INTEGER` |
| `unsignedbiginteger` | `unsignedbiginteger` | `INTEGER` |
| `float` | `float` | `REAL` |
| `decimal` | `decimal` | `NUMERIC` |
| `boolean` | `boolean` | `BOOLEAN` |
| `datetime` | `datetime` | `TEXT` |
| `binary` | `binary` | `BLOB` |
| `uuid` | `uuid` | `TEXT` |
| `reference` | `reference` | `INTEGER` |
| `string` | `{ type: string }` | `TEXT` |
| `string` | `{ type: string, size: "unlimited" }` | `TEXT` |
| `string` | `{ type: string, size: 64 }` | `VARCHAR(64)` |
| `nope` | `nope` | `InvalidOperationException` |
| `string` | `TEXT` | `string` |
| `integer` | `INTEGER` | `integer` |
| `nope` | `nope` | `InvalidOperationException` |

</div>

##### RowTypeConverters

<div class="driver-conversions driver-conversions-cells">

| Type | From Type | From | To Type | To |
|---|---|---|---|---|
| `boolean` | `long` | `1` | `bool` | `true` |
| `boolean` | `long` | `0` | `bool` | `false` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000Z"` | `DateTime` | `2020-01-02T03:04:05.000Z` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000+00:00"` | `DateTime` | `2020-01-02T03:04:05.000Z` |
| `uuid` | `Guid` | `550e8400-e29b-41d4-a716-446655440000` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `uuid` | `byte[]` | `[0,132,14,85,155,226,212,65,167,22,68,102,85,68,0,0]` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `long` | `7` | `string` | `"7"` |
| `decimal` | `double` | `10.5` | `string` | `"10.5"` |
| `decimal` | `string` | `"10.50"` | `string` | `"10.5"` |
| `decimal` | `string` | `"10.50000000000000"` | `string` | `"10.5"` |
| `decimal` | `long` | `0` | `string` | `"0"` |
| `decimal` | `string` | `"0.00"` | `string` | `"0"` |
| `integer` | `string` | `"10"` | `long` | `10` |
| `integer` | `string` | `"0"` | `long` | `0` |
| `integer` | `double` | `10` | `long` | `10` |
| `integer` | `string` | `""` | `FormatException` | `FormatException` |
| `integer` | `string` | `"1.0"` | `long` | `1` |
| `integer` | `string` | `"10.0"` | `long` | `10` |
| `integer` | `string` | `"10.00000000000000"` | `long` | `10` |
| `integer` | `string` | `"10.50000000000000"` | `FormatException` | `FormatException` |
| `boolean` | `bool` | `true` | `long` | `1` |
| `boolean` | `bool` | `false` | `long` | `0` |
| `uuid` | `Guid` | `550e8400-e29b-41d4-a716-446655440000` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `decimal` | `10.5` | `string` | `"10.5"` |

</div>

##### DefaultValueConverter

<div class="driver-conversions">

| Column type | From | To |
|---|---|---|
| `datetime` | `Now` | `(strftime('%Y-%m-%dT%H:%M:%f', 'now', 'localtime'))` |
| `datetime` | `UtcNow` | `(strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))` |
| `datetime` | `DateTime('2020-01-01T00:00:00Z')` | `'2020-01-01T00:00:00Z'` |
| `uuid` | `Empty` | `'00000000-0000-0000-0000-000000000000'` |
| `uuid` | `uuid('11111111-1111-1111-1111-111111111111')` | `'11111111-1111-1111-1111-111111111111'` |
| `binary` | `Hex('ab')` | `X'ab'` |
| `boolean` | `true` | `1` |
| `boolean` | `false` | `0` |
| `string` | `hi` | `'hi'` |
| `integer` | `7` | `7` |
| `reference` | `1` | `null` |
| `nope` | `x` | `InvalidOperationException` |
| `datetime` | `2020-01-01T00:00:00Z` | `InvalidOperationException` |
| `datetime` | `(strftime('%Y-%m-%dT%H:%M:%f', 'now', 'localtime'))` | `Now` |
| `datetime` | `(strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))` | `UtcNow` |
| `datetime` | `'2020-01-01T00:00:00Z'` | `DateTime('2020-01-01T00:00:00Z')` |
| `binary` | `X'ab'` | `Hex('ab')` |
| `string` | `'hi'` | `String` |
| `string` | `oops` | `InvalidOperationException` |

</div>

##### ChangeLogs

_None._

#### MySQL {#csharp-mysql}

<a href="#csharp" class="driver-back">← C# drivers</a>

##### Information

- MySQL / MariaDB server driver.
- Full connection, command, transaction, and repository support.

##### Overrides

- Overrides SelectInsertedIdStatement to SELECT LAST_INSERT_ID() AS {column}
- Overrides CreateTableStatement identity to AUTO_INCREMENT
- Overrides CreateTableStatement type mapping (int→INT, uuid→CHAR(36), string/datetime→TEXT, bool→TINYINT, decimal→DECIMAL(18,4), float→DOUBLE, binary→BLOB)

##### TypeConverter

<div class="driver-conversions">

| Type | From | To |
|---|---|---|
| `string` | `string` | `TEXT` |
| `character` | `character` | `CHAR(1)` |
| `integer` | `integer` | `INT` |
| `unsignedinteger` | `unsignedinteger` | `INT UNSIGNED` |
| `smallinteger` | `smallinteger` | `SMALLINT` |
| `unsignedsmallinteger` | `unsignedsmallinteger` | `SMALLINT UNSIGNED` |
| `biginteger` | `biginteger` | `BIGINT` |
| `unsignedbiginteger` | `unsignedbiginteger` | `BIGINT UNSIGNED` |
| `float` | `float` | `DOUBLE` |
| `decimal` | `decimal` | `DECIMAL(10, 2)` |
| `boolean` | `boolean` | `TINYINT(1)` |
| `datetime` | `datetime` | `DATETIME(3)` |
| `binary` | `binary` | `BLOB` |
| `uuid` | `uuid` | `CHAR(36)` |
| `reference` | `reference` | `INT` |
| `string` | `{ type: string }` | `TEXT` |
| `string` | `{ type: string, size: 64 }` | `VARCHAR(64)` |
| `string` | `{ type: string, size: 20000 }` | `LONGTEXT` |
| `character` | `{ type: character, size: 4 }` | `CHAR(4)` |
| `decimal` | `{ type: decimal, size: [8,3] }` | `DECIMAL(8, 3)` |
| `binary` | `{ type: binary, size: 16 }` | `VARBINARY(16)` |
| `binary` | `{ type: binary, size: 70000 }` | `LONGBLOB` |
| `nope` | `nope` | `InvalidOperationException` |
| `decimal` | `{ type: decimal, name: amount, size: 8 }` | `InvalidOperationException` |
| `integer` | `INT` | `integer` |
| `nope` | `nope` | `InvalidOperationException` |

</div>

##### RowTypeConverters

<div class="driver-conversions driver-conversions-cells">

| Type | From Type | From | To Type | To |
|---|---|---|---|---|
| `boolean` | `long` | `1` | `bool` | `true` |
| `boolean` | `long` | `0` | `bool` | `false` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000Z"` | `DateTime` | `2020-01-02T03:04:05.000Z` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000+00:00"` | `DateTime` | `2020-01-02T03:04:05.000Z` |
| `uuid` | `Guid` | `550e8400-e29b-41d4-a716-446655440000` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `uuid` | `byte[]` | `[0,132,14,85,155,226,212,65,167,22,68,102,85,68,0,0]` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `long` | `7` | `string` | `"7"` |
| `decimal` | `double` | `10.5` | `string` | `"10.5"` |
| `decimal` | `string` | `"10.50"` | `string` | `"10.5"` |
| `decimal` | `string` | `"10.50000000000000"` | `string` | `"10.5"` |
| `decimal` | `long` | `0` | `string` | `"0"` |
| `decimal` | `string` | `"0.00"` | `string` | `"0"` |
| `integer` | `string` | `"10"` | `long` | `10` |
| `integer` | `string` | `"0"` | `long` | `0` |
| `integer` | `double` | `10` | `long` | `10` |
| `integer` | `string` | `""` | `FormatException` | `FormatException` |
| `integer` | `string` | `"1.0"` | `long` | `1` |
| `integer` | `string` | `"10.0"` | `long` | `10` |
| `integer` | `string` | `"10.00000000000000"` | `long` | `10` |
| `integer` | `string` | `"10.50000000000000"` | `FormatException` | `FormatException` |
| `boolean` | `bool` | `true` | `long` | `1` |
| `boolean` | `bool` | `false` | `long` | `0` |
| `uuid` | `Guid` | `550e8400-e29b-41d4-a716-446655440000` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `decimal` | `10.5` | `string` | `"10.5"` |
| `binary` | `string` | `AQIDBA==` | `byte[]` | `[1,2,3,4]` |
| `binary` | `string` | `latin1(1, 2, 3, 4)` | `byte[]` | `[1,2,3,4]` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000Z"` | `string` | `"2020-01-02 03:04:05.000"` |
| `binary` | `string` | `AQIDBA==` | `byte[]` | `[1,2,3,4]` |

</div>

##### DefaultValueConverter

<div class="driver-conversions">

| Column type | From | To |
|---|---|---|
| `datetime` | `Now` | `(NOW(3))` |
| `datetime` | `UtcNow` | `(UTC_TIMESTAMP(3))` |
| `uuid` | `NewId` | `(UUID())` |
| `binary` | `Hex('ab')` | `(X'ab')` |
| `boolean` | `true` | `1` |
| `boolean` | `false` | `0` |
| `string` | `hi` | `('hi')` |
| `integer` | `7` | `7` |
| `reference` | `1` | `null` |
| `nope` | `x` | `InvalidOperationException` |
| `binary` | `(X'ab')` | `Hex('ab')` |
| `binary` | `X'ab'` | `Hex('ab')` |
| `string` | `('hi')` | `String` |
| `string` | `'hi'` | `String` |
| `uuid` | `(UUID())` | `NewId` |
| `binary` | `X'ab')` | `InvalidOperationException` |
| `string` | `'hi')` | `InvalidOperationException` |

</div>

##### ChangeLogs

_None._

#### PostgreSQL {#csharp-postgres}

<a href="#csharp" class="driver-back">← C# drivers</a>

##### Information

- PostgreSQL server driver.
- Full connection, command, transaction, and repository support.

##### Overrides

- Overrides SelectInsertedIdStatement to SELECT lastval() AS {column}
- Overrides CreateTableStatement identity to GENERATED BY DEFAULT AS IDENTITY
- Overrides CreateTableStatement boolean defaults (0/1 → TRUE/FALSE)
- Overrides CreateTableStatement type mapping (int→INTEGER, uuid→UUID, string→TEXT, bool→BOOLEAN, decimal→NUMERIC, float→DOUBLE PRECISION, datetime→TIMESTAMPTZ, binary→BYTEA)

##### TypeConverter

<div class="driver-conversions">

| Type | From | To |
|---|---|---|
| `string` | `string` | `TEXT` |
| `character` | `character` | `CHAR(1)` |
| `integer` | `integer` | `INTEGER` |
| `unsignedinteger` | `unsignedinteger` | `BIGINT` |
| `smallinteger` | `smallinteger` | `SMALLINT` |
| `unsignedsmallinteger` | `unsignedsmallinteger` | `INTEGER` |
| `biginteger` | `biginteger` | `BIGINT` |
| `unsignedbiginteger` | `unsignedbiginteger` | `NUMERIC(20)` |
| `float` | `float` | `DOUBLE PRECISION` |
| `decimal` | `decimal` | `NUMERIC` |
| `boolean` | `boolean` | `BOOLEAN` |
| `datetime` | `datetime` | `TIMESTAMPTZ` |
| `binary` | `binary` | `BYTEA` |
| `uuid` | `uuid` | `UUID` |
| `reference` | `reference` | `INTEGER` |
| `string` | `{ type: string, size: 64 }` | `VARCHAR(64)` |
| `character` | `{ type: character, size: 4 }` | `CHAR(4)` |
| `decimal` | `{ type: decimal, size: [10,2] }` | `NUMERIC(10, 2)` |
| `nope` | `nope` | `InvalidOperationException` |
| `integer` | `INTEGER` | `integer` |
| `unsignedinteger` | `BIGINT` | `unsignedinteger` |
| `nope` | `nope` | `InvalidOperationException` |

</div>

##### RowTypeConverters

<div class="driver-conversions driver-conversions-cells">

| Type | From Type | From | To Type | To |
|---|---|---|---|---|
| `boolean` | `long` | `1` | `bool` | `true` |
| `boolean` | `long` | `0` | `bool` | `false` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000Z"` | `DateTime` | `2020-01-02T03:04:05.000Z` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000+00:00"` | `DateTime` | `2020-01-02T03:04:05.000Z` |
| `uuid` | `Guid` | `550e8400-e29b-41d4-a716-446655440000` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `uuid` | `byte[]` | `[0,132,14,85,155,226,212,65,167,22,68,102,85,68,0,0]` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `long` | `7` | `string` | `"7"` |
| `decimal` | `double` | `10.5` | `string` | `"10.5"` |
| `decimal` | `string` | `"10.50"` | `string` | `"10.5"` |
| `decimal` | `string` | `"10.50000000000000"` | `string` | `"10.5"` |
| `decimal` | `long` | `0` | `string` | `"0"` |
| `decimal` | `string` | `"0.00"` | `string` | `"0"` |
| `integer` | `string` | `"10"` | `long` | `10` |
| `integer` | `string` | `"0"` | `long` | `0` |
| `integer` | `double` | `10` | `long` | `10` |
| `integer` | `string` | `""` | `FormatException` | `FormatException` |
| `integer` | `string` | `"1.0"` | `long` | `1` |
| `integer` | `string` | `"10.0"` | `long` | `10` |
| `integer` | `string` | `"10.00000000000000"` | `long` | `10` |
| `integer` | `string` | `"10.50000000000000"` | `FormatException` | `FormatException` |
| `boolean` | `bool` | `true` | `long` | `1` |
| `boolean` | `bool` | `false` | `long` | `0` |
| `uuid` | `Guid` | `550e8400-e29b-41d4-a716-446655440000` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `decimal` | `10.5` | `string` | `"10.5"` |
| `binary` | `string` | `AQIDBA==` | `byte[]` | `[1,2,3,4]` |
| `binary` | `string` | `AQIDBA==` | `byte[]` | `[1,2,3,4]` |

</div>

##### DefaultValueConverter

<div class="driver-conversions">

| Column type | From | To |
|---|---|---|
| `datetime` | `Now` | `LOCALTIMESTAMP` |
| `datetime` | `UtcNow` | `(NOW() AT TIME ZONE 'UTC')` |
| `uuid` | `NewId` | `gen_random_uuid()` |
| `uuid` | `Empty` | `'00000000-0000-0000-0000-000000000000'` |
| `binary` | `Hex('ab')` | `'\xab'` |
| `boolean` | `true` | `TRUE` |
| `boolean` | `false` | `FALSE` |
| `string` | `hi` | `'hi'` |
| `integer` | `7` | `7` |
| `reference` | `1` | `null` |
| `nope` | `x` | `InvalidOperationException` |
| `datetime` | `LOCALTIMESTAMP` | `Now` |
| `datetime` | `(NOW() AT TIME ZONE 'UTC')` | `UtcNow` |
| `uuid` | `gen_random_uuid()` | `NewId` |
| `binary` | `'\xab'` | `Hex('ab')` |
| `string` | `'hi'` | `String` |
| `datetime` | `nope` | `InvalidOperationException` |

</div>

##### ChangeLogs

_None._

### Rust {#rust}

<a href="#languages" class="driver-back">← Languages and Datasource Providers</a>

Drivers for Rust. Click a tile for information, Overrides, type_converter, row_type_converters, and default_value_converter from that `Driver`.

<div class="driver-header">
  <a class="driver-tile" href="#rust-sqlite">
    <img src="/drivers/sqlite.svg" alt="" width="48" height="48" />
    <span>SQLite</span>
  </a>
  <a class="driver-tile" href="#rust-mysql">
    <img src="/drivers/mysql.svg" alt="" width="48" height="48" />
    <span>MySQL</span>
  </a>
  <a class="driver-tile" href="#rust-postgres">
    <img src="/drivers/postgres.svg" alt="" width="48" height="48" />
    <span>PostgreSQL</span>
  </a>
</div>

#### SQLite {#rust-sqlite}

<a href="#rust" class="driver-back">← Rust drivers</a>

##### information

- Embedded SQL database for local development and tests.
- Full connection, command, transaction, and repository support.

##### Overrides

- Overrides SelectInsertedIdStatement to SELECT last_insert_rowid() AS {column}
- Overrides CreateTableStatement type mapping (int→INTEGER, bool→BOOLEAN, uuid/string/datetime→TEXT, decimal→NUMERIC, float→REAL, binary→BLOB)

##### type_converter

<div class="driver-conversions">

| Type | From | To |
|---|---|---|
| `string` | `string` | `TEXT` |
| `character` | `character` | `TEXT` |
| `integer` | `integer` | `INTEGER` |
| `unsignedinteger` | `unsignedinteger` | `INTEGER` |
| `smallinteger` | `smallinteger` | `INTEGER` |
| `unsignedsmallinteger` | `unsignedsmallinteger` | `INTEGER` |
| `biginteger` | `biginteger` | `INTEGER` |
| `unsignedbiginteger` | `unsignedbiginteger` | `INTEGER` |
| `float` | `float` | `REAL` |
| `decimal` | `decimal` | `NUMERIC` |
| `boolean` | `boolean` | `BOOLEAN` |
| `datetime` | `datetime` | `TEXT` |
| `binary` | `binary` | `BLOB` |
| `uuid` | `uuid` | `TEXT` |
| `reference` | `reference` | `INTEGER` |
| `string` | `{ type: string }` | `TEXT` |
| `string` | `{ type: string, size: "unlimited" }` | `TEXT` |
| `string` | `{ type: string, size: 64 }` | `VARCHAR(64)` |
| `nope` | `nope` | `error` |
| `float` | `REAL` | `float` |
| `nope` | `nope` | `error` |

</div>

##### row_type_converters

<div class="driver-conversions driver-conversions-cells">

| Type | From Type | From | To Type | To |
|---|---|---|---|---|
| `boolean` | `i64` | `1` | `bool` | `true` |
| `boolean` | `i64` | `0` | `bool` | `false` |
| `datetime` | `String` | `"2020-01-02T03:04:05.000Z"` | `DateTime<Utc>` | `2020-01-02T03:04:05.000Z` |
| `datetime` | `String` | `"2020-01-02T03:04:05.000+00:00"` | `DateTime<Utc>` | `2020-01-02T03:04:05.000Z` |
| `uuid` | `Uuid` | `550e8400-e29b-41d4-a716-446655440000` | `String` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `uuid` | `Vec<u8>` | `[85,14,132,0,226,155,65,212,167,22,68,102,85,68,0,0]` | `String` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `i64` | `7` | `String` | `"7"` |
| `decimal` | `f64` | `10.5` | `String` | `"10.5"` |
| `decimal` | `String` | `"10.50"` | `String` | `"10.5"` |
| `decimal` | `String` | `"10.50000000000000"` | `String` | `"10.5"` |
| `decimal` | `i64` | `0` | `String` | `"0"` |
| `decimal` | `String` | `"0.00"` | `String` | `"0"` |
| `integer` | `String` | `"10"` | `i64` | `10` |
| `integer` | `String` | `"0"` | `i64` | `0` |
| `integer` | `f64` | `10` | `i64` | `10` |
| `integer` | `String` | `""` | `error` | `error` |
| `integer` | `String` | `"1.0"` | `i64` | `1` |
| `integer` | `String` | `"10.0"` | `i64` | `10` |
| `integer` | `String` | `"10.00000000000000"` | `i64` | `10` |
| `integer` | `String` | `"10.50000000000000"` | `error` | `error` |
| `boolean` | `bool` | `true` | `i64` | `1` |
| `boolean` | `bool` | `false` | `i64` | `0` |
| `uuid` | `Uuid` | `550e8400-e29b-41d4-a716-446655440000` | `String` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `Decimal` | `10.5` | `String` | `"10.5"` |

</div>

##### default_value_converter

<div class="driver-conversions">

| Column type | From | To |
|---|---|---|
| `datetime` | `Now` | `(strftime('%Y-%m-%dT%H:%M:%f', 'now', 'localtime'))` |
| `datetime` | `UtcNow` | `(strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))` |
| `binary` | `Hex('ab')` | `X'ab'` |
| `boolean` | `true` | `1` |
| `boolean` | `false` | `0` |
| `string` | `hi` | `'hi'` |
| `nope` | `x` | `error` |
| `datetime` | `(strftime('%Y-%m-%dT%H:%M:%f', 'now', 'localtime'))` | `Now` |
| `datetime` | `(strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))` | `UtcNow` |
| `binary` | `X'ab'` | `Hex('ab')` |
| `string` | `'hi'` | `hi` |
| `string` | `oops` | `error` |

</div>

##### change_logs

_None._

#### MySQL {#rust-mysql}

<a href="#rust" class="driver-back">← Rust drivers</a>

##### information

- MySQL / MariaDB server driver.
- Full connection, command, transaction, and repository support.

##### Overrides

- Overrides SelectInsertedIdStatement to SELECT LAST_INSERT_ID() AS {column}
- Overrides CreateTableStatement identity to AUTO_INCREMENT
- Overrides CreateTableStatement type mapping (int→INT, uuid→CHAR(36), string/datetime→TEXT, bool→TINYINT, decimal→DECIMAL(18,4), float→DOUBLE, binary→BLOB)

##### type_converter

<div class="driver-conversions">

| Type | From | To |
|---|---|---|
| `string` | `string` | `TEXT` |
| `character` | `character` | `CHAR(1)` |
| `integer` | `integer` | `INT` |
| `unsignedinteger` | `unsignedinteger` | `INT UNSIGNED` |
| `smallinteger` | `smallinteger` | `SMALLINT` |
| `unsignedsmallinteger` | `unsignedsmallinteger` | `SMALLINT UNSIGNED` |
| `biginteger` | `biginteger` | `BIGINT` |
| `unsignedbiginteger` | `unsignedbiginteger` | `BIGINT UNSIGNED` |
| `float` | `float` | `DOUBLE` |
| `decimal` | `decimal` | `DECIMAL(10, 2)` |
| `boolean` | `boolean` | `TINYINT(1)` |
| `datetime` | `datetime` | `DATETIME(3)` |
| `binary` | `binary` | `BLOB` |
| `uuid` | `uuid` | `CHAR(36)` |
| `reference` | `reference` | `INT` |
| `string` | `{ type: string }` | `TEXT` |
| `string` | `{ type: string, size: 64 }` | `VARCHAR(64)` |
| `string` | `{ type: string, size: 20000 }` | `LONGTEXT` |
| `character` | `{ type: character, size: 4 }` | `CHAR(4)` |
| `decimal` | `{ type: decimal, size: [8,3] }` | `DECIMAL(8, 3)` |
| `binary` | `{ type: binary, size: 16 }` | `VARBINARY(16)` |
| `binary` | `{ type: binary, size: 70000 }` | `LONGBLOB` |
| `nope` | `nope` | `error` |
| `decimal` | `{ type: decimal, name: amount, size: 8 }` | `error` |
| `integer` | `INT` | `integer` |
| `nope` | `nope` | `error` |

</div>

##### row_type_converters

<div class="driver-conversions driver-conversions-cells">

| Type | From Type | From | To Type | To |
|---|---|---|---|---|
| `boolean` | `i64` | `1` | `bool` | `true` |
| `boolean` | `i64` | `0` | `bool` | `false` |
| `datetime` | `String` | `"2020-01-02T03:04:05.000Z"` | `DateTime<Utc>` | `2020-01-02T03:04:05.000Z` |
| `datetime` | `String` | `"2020-01-02T03:04:05.000+00:00"` | `DateTime<Utc>` | `2020-01-02T03:04:05.000Z` |
| `uuid` | `Uuid` | `550e8400-e29b-41d4-a716-446655440000` | `String` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `uuid` | `Vec<u8>` | `[85,14,132,0,226,155,65,212,167,22,68,102,85,68,0,0]` | `String` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `i64` | `7` | `String` | `"7"` |
| `decimal` | `f64` | `10.5` | `String` | `"10.5"` |
| `decimal` | `String` | `"10.50"` | `String` | `"10.5"` |
| `decimal` | `String` | `"10.50000000000000"` | `String` | `"10.5"` |
| `decimal` | `i64` | `0` | `String` | `"0"` |
| `decimal` | `String` | `"0.00"` | `String` | `"0"` |
| `integer` | `String` | `"10"` | `i64` | `10` |
| `integer` | `String` | `"0"` | `i64` | `0` |
| `integer` | `f64` | `10` | `i64` | `10` |
| `integer` | `String` | `""` | `error` | `error` |
| `integer` | `String` | `"1.0"` | `i64` | `1` |
| `integer` | `String` | `"10.0"` | `i64` | `10` |
| `integer` | `String` | `"10.00000000000000"` | `i64` | `10` |
| `integer` | `String` | `"10.50000000000000"` | `error` | `error` |
| `boolean` | `bool` | `true` | `i64` | `1` |
| `boolean` | `bool` | `false` | `i64` | `0` |
| `uuid` | `Uuid` | `550e8400-e29b-41d4-a716-446655440000` | `String` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `Decimal` | `10.5` | `String` | `"10.5"` |
| `binary` | `String` | `AQIDBA==` | `Vec<u8>` | `[1,2,3,4]` |
| `binary` | `String` | `latin1(1, 2, 3, 4)` | `Vec<u8>` | `[1,2,3,4]` |
| `datetime` | `String` | `"2020-01-02T03:04:05.000Z"` | `String` | `"2020-01-02 03:04:05.000"` |
| `binary` | `String` | `AQIDBA==` | `Vec<u8>` | `[1,2,3,4]` |

</div>

##### default_value_converter

<div class="driver-conversions">

| Column type | From | To |
|---|---|---|
| `datetime` | `Now` | `(NOW(3))` |
| `datetime` | `UtcNow` | `(UTC_TIMESTAMP(3))` |
| `uuid` | `NewId` | `(UUID())` |
| `binary` | `Hex('ab')` | `(X'ab')` |
| `boolean` | `true` | `1` |
| `boolean` | `false` | `0` |
| `string` | `hi` | `('hi')` |
| `nope` | `x` | `error` |
| `binary` | `(X'ab')` | `Hex('ab')` |
| `binary` | `X'ab'` | `Hex('ab')` |
| `string` | `('hi')` | `hi` |
| `string` | `'hi'` | `hi` |
| `uuid` | `(UUID())` | `NewId` |
| `binary` | `X'ab')` | `error` |
| `string` | `'hi')` | `error` |

</div>

##### change_logs

_None._

#### PostgreSQL {#rust-postgres}

<a href="#rust" class="driver-back">← Rust drivers</a>

##### information

- PostgreSQL server driver.
- Full connection, command, transaction, and repository support.

##### Overrides

- Overrides SelectInsertedIdStatement to SELECT lastval() AS {column}
- Overrides CreateTableStatement identity to GENERATED BY DEFAULT AS IDENTITY
- Overrides CreateTableStatement boolean defaults (0/1 → TRUE/FALSE)
- Overrides CreateTableStatement type mapping (int→INTEGER, uuid→UUID, string→TEXT, bool→BOOLEAN, decimal→NUMERIC, float→DOUBLE PRECISION, datetime→TIMESTAMPTZ, binary→BYTEA)

##### type_converter

<div class="driver-conversions">

| Type | From | To |
|---|---|---|
| `string` | `string` | `TEXT` |
| `character` | `character` | `CHAR(1)` |
| `integer` | `integer` | `INTEGER` |
| `unsignedinteger` | `unsignedinteger` | `BIGINT` |
| `smallinteger` | `smallinteger` | `SMALLINT` |
| `unsignedsmallinteger` | `unsignedsmallinteger` | `INTEGER` |
| `biginteger` | `biginteger` | `BIGINT` |
| `unsignedbiginteger` | `unsignedbiginteger` | `NUMERIC(20)` |
| `float` | `float` | `DOUBLE PRECISION` |
| `decimal` | `decimal` | `NUMERIC` |
| `boolean` | `boolean` | `BOOLEAN` |
| `datetime` | `datetime` | `TIMESTAMPTZ` |
| `binary` | `binary` | `BYTEA` |
| `uuid` | `uuid` | `UUID` |
| `reference` | `reference` | `INTEGER` |
| `string` | `{ type: string, size: 64 }` | `VARCHAR(64)` |
| `character` | `{ type: character, size: 4 }` | `CHAR(4)` |
| `decimal` | `{ type: decimal, size: [10,2] }` | `NUMERIC(10, 2)` |
| `nope` | `nope` | `error` |
| `datetime` | `TIMESTAMPTZ` | `datetime` |
| `uuid` | `UUID` | `uuid` |
| `nope` | `nope` | `error` |

</div>

##### row_type_converters

<div class="driver-conversions driver-conversions-cells">

| Type | From Type | From | To Type | To |
|---|---|---|---|---|
| `boolean` | `i64` | `1` | `bool` | `true` |
| `boolean` | `i64` | `0` | `bool` | `false` |
| `datetime` | `String` | `"2020-01-02T03:04:05.000Z"` | `DateTime<Utc>` | `2020-01-02T03:04:05.000Z` |
| `datetime` | `String` | `"2020-01-02T03:04:05.000+00:00"` | `DateTime<Utc>` | `2020-01-02T03:04:05.000Z` |
| `uuid` | `Uuid` | `550e8400-e29b-41d4-a716-446655440000` | `String` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `uuid` | `Vec<u8>` | `[85,14,132,0,226,155,65,212,167,22,68,102,85,68,0,0]` | `String` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `i64` | `7` | `String` | `"7"` |
| `decimal` | `f64` | `10.5` | `String` | `"10.5"` |
| `decimal` | `String` | `"10.50"` | `String` | `"10.5"` |
| `decimal` | `String` | `"10.50000000000000"` | `String` | `"10.5"` |
| `decimal` | `i64` | `0` | `String` | `"0"` |
| `decimal` | `String` | `"0.00"` | `String` | `"0"` |
| `integer` | `String` | `"10"` | `i64` | `10` |
| `integer` | `String` | `"0"` | `i64` | `0` |
| `integer` | `f64` | `10` | `i64` | `10` |
| `integer` | `String` | `""` | `error` | `error` |
| `integer` | `String` | `"1.0"` | `i64` | `1` |
| `integer` | `String` | `"10.0"` | `i64` | `10` |
| `integer` | `String` | `"10.00000000000000"` | `i64` | `10` |
| `integer` | `String` | `"10.50000000000000"` | `error` | `error` |
| `boolean` | `bool` | `true` | `i64` | `1` |
| `boolean` | `bool` | `false` | `i64` | `0` |
| `uuid` | `Uuid` | `550e8400-e29b-41d4-a716-446655440000` | `String` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `Decimal` | `10.5` | `String` | `"10.5"` |
| `binary` | `String` | `AQIDBA==` | `Vec<u8>` | `[1,2,3,4]` |
| `binary` | `String` | `AQIDBA==` | `Vec<u8>` | `[1,2,3,4]` |

</div>

##### default_value_converter

<div class="driver-conversions">

| Column type | From | To |
|---|---|---|
| `datetime` | `Now` | `LOCALTIMESTAMP` |
| `datetime` | `UtcNow` | `(NOW() AT TIME ZONE 'UTC')` |
| `uuid` | `NewId` | `gen_random_uuid()` |
| `binary` | `Hex('ab')` | `'\xab'` |
| `boolean` | `true` | `TRUE` |
| `boolean` | `false` | `FALSE` |
| `string` | `hi` | `'hi'` |
| `nope` | `x` | `error` |
| `datetime` | `LOCALTIMESTAMP` | `Now` |
| `datetime` | `(NOW() AT TIME ZONE 'UTC')` | `UtcNow` |
| `uuid` | `gen_random_uuid()` | `NewId` |
| `binary` | `'\xab'` | `Hex('ab')` |
| `string` | `'hi'` | `hi` |
| `datetime` | `nope` | `error` |

</div>

##### change_logs

_None._

### TypeScript {#typescript}

<a href="#languages" class="driver-back">← Languages and Datasource Providers</a>

Drivers for TypeScript. Click a tile for information, Overrides, typeConverter, rowTypeConverters, and defaultValueConverter from that `IDriver`.

<div class="driver-header">
  <a class="driver-tile" href="#typescript-sqlite">
    <img src="/drivers/sqlite.svg" alt="" width="48" height="48" />
    <span>SQLite</span>
  </a>
  <a class="driver-tile" href="#typescript-mysql">
    <img src="/drivers/mysql.svg" alt="" width="48" height="48" />
    <span>MySQL</span>
  </a>
  <a class="driver-tile" href="#typescript-postgres">
    <img src="/drivers/postgres.svg" alt="" width="48" height="48" />
    <span>PostgreSQL</span>
  </a>
</div>

#### SQLite {#typescript-sqlite}

<a href="#typescript" class="driver-back">← TypeScript drivers</a>

##### information

- Embedded SQL database for local development and tests.
- Full connection, command, transaction, and repository support.

##### Overrides

- Overrides SelectInsertedIdStatement to SELECT last_insert_rowid() AS {column}
- Overrides CreateTableStatement type mapping (int→INTEGER, bool→BOOLEAN, uuid/string/datetime→TEXT, decimal→NUMERIC, float→REAL, binary→BLOB)

##### typeConverter

<div class="driver-conversions">

| Type | From | To |
|---|---|---|
| `string` | `string` | `TEXT` |
| `character` | `character` | `TEXT` |
| `integer` | `integer` | `INTEGER` |
| `unsignedinteger` | `unsignedinteger` | `INTEGER` |
| `smallinteger` | `smallinteger` | `INTEGER` |
| `unsignedsmallinteger` | `unsignedsmallinteger` | `INTEGER` |
| `biginteger` | `biginteger` | `INTEGER` |
| `unsignedbiginteger` | `unsignedbiginteger` | `INTEGER` |
| `float` | `float` | `REAL` |
| `decimal` | `decimal` | `NUMERIC` |
| `boolean` | `boolean` | `BOOLEAN` |
| `datetime` | `datetime` | `TEXT` |
| `binary` | `binary` | `BLOB` |
| `uuid` | `uuid` | `TEXT` |
| `reference` | `reference` | `INTEGER` |
| `string` | `{ type: string }` | `TEXT` |
| `string` | `{ type: string, size: "unlimited" }` | `TEXT` |
| `string` | `{ type: string, size: 64 }` | `VARCHAR(64)` |
| `nope` | `nope` | `Error` |
| `string` | `TEXT` | `string` |
| `integer` | `INTEGER` | `integer` |
| `nope` | `nope` | `Error` |

</div>

##### rowTypeConverters

<div class="driver-conversions driver-conversions-cells">

| Type | From Type | From | To Type | To |
|---|---|---|---|---|
| `boolean` | `number` | `1` | `boolean` | `true` |
| `boolean` | `number` | `0` | `boolean` | `false` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000Z"` | `Date` | `2020-01-02T03:04:05.000Z` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000+00:00"` | `Date` | `2020-01-02T03:04:05.000Z` |
| `uuid` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `uuid` | `Uint8Array` | `[85,14,132,0,226,155,65,212,167,22,68,102,85,68,0,0]` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `number` | `7` | `string` | `"7"` |
| `decimal` | `number` | `10.5` | `string` | `"10.5"` |
| `decimal` | `string` | `"10.50"` | `string` | `"10.5"` |
| `decimal` | `string` | `"10.50000000000000"` | `string` | `"10.5"` |
| `decimal` | `number` | `0` | `string` | `"0"` |
| `decimal` | `string` | `"0.00"` | `string` | `"0"` |
| `integer` | `string` | `"10"` | `number` | `10` |
| `integer` | `string` | `"0"` | `number` | `0` |
| `integer` | `number` | `10` | `number` | `10` |
| `integer` | `string` | `""` | `DatasourceError` | `DatasourceError` |
| `integer` | `string` | `"1.0"` | `number` | `1` |
| `integer` | `string` | `"10.0"` | `number` | `10` |
| `integer` | `string` | `"10.00000000000000"` | `number` | `10` |
| `integer` | `string` | `"10.50000000000000"` | `DatasourceError` | `DatasourceError` |
| `boolean` | `boolean` | `true` | `number` | `1` |
| `boolean` | `boolean` | `false` | `number` | `0` |
| `uuid` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `string` | `10.5` | `string` | `"10.5"` |

</div>

##### defaultValueConverter

<div class="driver-conversions">

| Column type | From | To |
|---|---|---|
| `datetime` | `Now` | `(strftime('%Y-%m-%dT%H:%M:%f', 'now', 'localtime'))` |
| `datetime` | `UtcNow` | `(strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))` |
| `datetime` | `DateTime('2020-01-01T00:00:00Z')` | `'2020-01-01T00:00:00Z'` |
| `uuid` | `Empty` | `'00000000-0000-0000-0000-000000000000'` |
| `uuid` | `uuid('11111111-1111-1111-1111-111111111111')` | `'11111111-1111-1111-1111-111111111111'` |
| `binary` | `Hex('ab')` | `X'ab'` |
| `boolean` | `true` | `1` |
| `boolean` | `false` | `0` |
| `string` | `hi` | `'hi'` |
| `integer` | `7` | `7` |
| `reference` | `1` | `null` |
| `nope` | `x` | `Error` |
| `datetime` | `2020-01-01T00:00:00Z` | `Error` |
| `datetime` | `(strftime('%Y-%m-%dT%H:%M:%f', 'now', 'localtime'))` | `Now` |
| `datetime` | `(strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))` | `UtcNow` |
| `datetime` | `'2020-01-01T00:00:00Z'` | `DateTime('2020-01-01T00:00:00Z')` |
| `binary` | `X'ab'` | `Hex('ab')` |
| `string` | `'hi'` | `hi` |
| `string` | `oops` | `Error` |

</div>

##### changeLogs

_None._

#### MySQL {#typescript-mysql}

<a href="#typescript" class="driver-back">← TypeScript drivers</a>

##### information

- MySQL / MariaDB server driver.
- Full connection, command, transaction, and repository support.

##### Overrides

- Overrides SelectInsertedIdStatement to SELECT LAST_INSERT_ID() AS {column}
- Overrides CreateTableStatement identity to AUTO_INCREMENT
- Overrides CreateTableStatement type mapping (int→INT, uuid→CHAR(36), string/datetime→TEXT, bool→TINYINT, decimal→DECIMAL(18,4), float→DOUBLE, binary→BLOB)

##### typeConverter

<div class="driver-conversions">

| Type | From | To |
|---|---|---|
| `string` | `string` | `TEXT` |
| `character` | `character` | `CHAR(1)` |
| `integer` | `integer` | `INT` |
| `unsignedinteger` | `unsignedinteger` | `INT UNSIGNED` |
| `smallinteger` | `smallinteger` | `SMALLINT` |
| `unsignedsmallinteger` | `unsignedsmallinteger` | `SMALLINT UNSIGNED` |
| `biginteger` | `biginteger` | `BIGINT` |
| `unsignedbiginteger` | `unsignedbiginteger` | `BIGINT UNSIGNED` |
| `float` | `float` | `DOUBLE` |
| `decimal` | `decimal` | `DECIMAL(10, 2)` |
| `boolean` | `boolean` | `TINYINT(1)` |
| `datetime` | `datetime` | `DATETIME(3)` |
| `binary` | `binary` | `BLOB` |
| `uuid` | `uuid` | `CHAR(36)` |
| `reference` | `reference` | `INT` |
| `string` | `{ type: string }` | `TEXT` |
| `string` | `{ type: string, size: 64 }` | `VARCHAR(64)` |
| `string` | `{ type: string, size: 20000 }` | `LONGTEXT` |
| `character` | `{ type: character, size: 4 }` | `CHAR(4)` |
| `decimal` | `{ type: decimal, size: [8,3] }` | `DECIMAL(8, 3)` |
| `binary` | `{ type: binary, size: 16 }` | `VARBINARY(16)` |
| `binary` | `{ type: binary, size: 70000 }` | `LONGBLOB` |
| `nope` | `nope` | `Error` |
| `decimal` | `{ type: decimal, name: amount, size: 8 }` | `Error` |
| `integer` | `INT` | `integer` |
| `nope` | `nope` | `Error` |

</div>

##### rowTypeConverters

<div class="driver-conversions driver-conversions-cells">

| Type | From Type | From | To Type | To |
|---|---|---|---|---|
| `boolean` | `number` | `1` | `boolean` | `true` |
| `boolean` | `number` | `0` | `boolean` | `false` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000Z"` | `Date` | `2020-01-02T03:04:05.000Z` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000+00:00"` | `Date` | `2020-01-02T03:04:05.000Z` |
| `uuid` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `uuid` | `Uint8Array` | `[85,14,132,0,226,155,65,212,167,22,68,102,85,68,0,0]` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `number` | `7` | `string` | `"7"` |
| `decimal` | `number` | `10.5` | `string` | `"10.5"` |
| `decimal` | `string` | `"10.50"` | `string` | `"10.5"` |
| `decimal` | `string` | `"10.50000000000000"` | `string` | `"10.5"` |
| `decimal` | `number` | `0` | `string` | `"0"` |
| `decimal` | `string` | `"0.00"` | `string` | `"0"` |
| `integer` | `string` | `"10"` | `number` | `10` |
| `integer` | `string` | `"0"` | `number` | `0` |
| `integer` | `number` | `10` | `number` | `10` |
| `integer` | `string` | `""` | `DatasourceError` | `DatasourceError` |
| `integer` | `string` | `"1.0"` | `number` | `1` |
| `integer` | `string` | `"10.0"` | `number` | `10` |
| `integer` | `string` | `"10.00000000000000"` | `number` | `10` |
| `integer` | `string` | `"10.50000000000000"` | `DatasourceError` | `DatasourceError` |
| `boolean` | `boolean` | `true` | `number` | `1` |
| `boolean` | `boolean` | `false` | `number` | `0` |
| `uuid` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `string` | `10.5` | `string` | `"10.5"` |
| `binary` | `string` | `AQIDBA==` | `Uint8Array` | `[1,2,3,4]` |
| `binary` | `string` | `latin1(1, 2, 3, 4)` | `Uint8Array` | `[1,2,3,4]` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000Z"` | `string` | `"2020-01-02 03:04:05.000"` |
| `binary` | `string` | `AQIDBA==` | `Uint8Array` | `[1,2,3,4]` |

</div>

##### defaultValueConverter

<div class="driver-conversions">

| Column type | From | To |
|---|---|---|
| `datetime` | `Now` | `(NOW(3))` |
| `datetime` | `UtcNow` | `(UTC_TIMESTAMP(3))` |
| `uuid` | `NewId` | `(UUID())` |
| `binary` | `Hex('ab')` | `(X'ab')` |
| `boolean` | `true` | `1` |
| `boolean` | `false` | `0` |
| `string` | `hi` | `('hi')` |
| `integer` | `7` | `7` |
| `reference` | `1` | `null` |
| `nope` | `x` | `Error` |
| `binary` | `(X'ab')` | `Hex('ab')` |
| `binary` | `X'ab'` | `Hex('ab')` |
| `string` | `('hi')` | `hi` |
| `string` | `'hi'` | `hi` |
| `uuid` | `(UUID())` | `NewId` |
| `binary` | `X'ab')` | `Error` |
| `string` | `'hi')` | `Error` |

</div>

##### changeLogs

_None._

#### PostgreSQL {#typescript-postgres}

<a href="#typescript" class="driver-back">← TypeScript drivers</a>

##### information

- PostgreSQL server driver.
- Full connection, command, transaction, and repository support.

##### Overrides

- Overrides SelectInsertedIdStatement to SELECT lastval() AS {column}
- Overrides CreateTableStatement identity to GENERATED BY DEFAULT AS IDENTITY
- Overrides CreateTableStatement boolean defaults (0/1 → TRUE/FALSE)
- Overrides CreateTableStatement type mapping (int→INTEGER, uuid→UUID, string→TEXT, bool→BOOLEAN, decimal→NUMERIC, float→DOUBLE PRECISION, datetime→TIMESTAMPTZ, binary→BYTEA)

##### typeConverter

<div class="driver-conversions">

| Type | From | To |
|---|---|---|
| `string` | `string` | `TEXT` |
| `character` | `character` | `CHAR(1)` |
| `integer` | `integer` | `INTEGER` |
| `unsignedinteger` | `unsignedinteger` | `BIGINT` |
| `smallinteger` | `smallinteger` | `SMALLINT` |
| `unsignedsmallinteger` | `unsignedsmallinteger` | `INTEGER` |
| `biginteger` | `biginteger` | `BIGINT` |
| `unsignedbiginteger` | `unsignedbiginteger` | `NUMERIC(20)` |
| `float` | `float` | `DOUBLE PRECISION` |
| `decimal` | `decimal` | `NUMERIC` |
| `boolean` | `boolean` | `BOOLEAN` |
| `datetime` | `datetime` | `TIMESTAMPTZ` |
| `binary` | `binary` | `BYTEA` |
| `uuid` | `uuid` | `UUID` |
| `reference` | `reference` | `INTEGER` |
| `string` | `{ type: string, size: 64 }` | `VARCHAR(64)` |
| `character` | `{ type: character, size: 4 }` | `CHAR(4)` |
| `decimal` | `{ type: decimal, size: [10,2] }` | `NUMERIC(10, 2)` |
| `nope` | `nope` | `Error` |
| `integer` | `INTEGER` | `integer` |
| `unsignedinteger` | `BIGINT` | `unsignedinteger` |
| `nope` | `nope` | `Error` |

</div>

##### rowTypeConverters

<div class="driver-conversions driver-conversions-cells">

| Type | From Type | From | To Type | To |
|---|---|---|---|---|
| `boolean` | `number` | `1` | `boolean` | `true` |
| `boolean` | `number` | `0` | `boolean` | `false` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000Z"` | `Date` | `2020-01-02T03:04:05.000Z` |
| `datetime` | `string` | `"2020-01-02T03:04:05.000+00:00"` | `Date` | `2020-01-02T03:04:05.000Z` |
| `uuid` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `uuid` | `Uint8Array` | `[85,14,132,0,226,155,65,212,167,22,68,102,85,68,0,0]` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `number` | `7` | `string` | `"7"` |
| `decimal` | `number` | `10.5` | `string` | `"10.5"` |
| `decimal` | `string` | `"10.50"` | `string` | `"10.5"` |
| `decimal` | `string` | `"10.50000000000000"` | `string` | `"10.5"` |
| `decimal` | `number` | `0` | `string` | `"0"` |
| `decimal` | `string` | `"0.00"` | `string` | `"0"` |
| `integer` | `string` | `"10"` | `number` | `10` |
| `integer` | `string` | `"0"` | `number` | `0` |
| `integer` | `number` | `10` | `number` | `10` |
| `integer` | `string` | `""` | `DatasourceError` | `DatasourceError` |
| `integer` | `string` | `"1.0"` | `number` | `1` |
| `integer` | `string` | `"10.0"` | `number` | `10` |
| `integer` | `string` | `"10.00000000000000"` | `number` | `10` |
| `integer` | `string` | `"10.50000000000000"` | `DatasourceError` | `DatasourceError` |
| `boolean` | `boolean` | `true` | `number` | `1` |
| `boolean` | `boolean` | `false` | `number` | `0` |
| `uuid` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` | `string` | `"550e8400-e29b-41d4-a716-446655440000"` |
| `decimal` | `string` | `10.5` | `string` | `"10.5"` |
| `binary` | `string` | `AQIDBA==` | `Uint8Array` | `[1,2,3,4]` |
| `binary` | `string` | `AQIDBA==` | `Uint8Array` | `[1,2,3,4]` |

</div>

##### defaultValueConverter

<div class="driver-conversions">

| Column type | From | To |
|---|---|---|
| `datetime` | `Now` | `LOCALTIMESTAMP` |
| `datetime` | `UtcNow` | `(NOW() AT TIME ZONE 'UTC')` |
| `uuid` | `NewId` | `gen_random_uuid()` |
| `uuid` | `Empty` | `'00000000-0000-0000-0000-000000000000'` |
| `binary` | `Hex('ab')` | `'\xab'` |
| `boolean` | `true` | `TRUE` |
| `boolean` | `false` | `FALSE` |
| `string` | `hi` | `'hi'` |
| `integer` | `7` | `7` |
| `reference` | `1` | `null` |
| `nope` | `x` | `Error` |
| `datetime` | `LOCALTIMESTAMP` | `Now` |
| `datetime` | `(NOW() AT TIME ZONE 'UTC')` | `UtcNow` |
| `uuid` | `gen_random_uuid()` | `NewId` |
| `binary` | `'\xab'` | `Hex('ab')` |
| `string` | `'hi'` | `hi` |
| `datetime` | `nope` | `Error` |

</div>

##### changeLogs

_None._

## Documentation

- [Contacts CLI](docs/quickstarts/contacts-cli.md)
- [CRUD Service Methods](docs/crud-service-methods.md)
- [Examples](docs/examples.md)

### Articles

- [The Mapping and Converting Pipelines](docs/tutorials/mapping-converting-pipelines.md)

### Code Reference

- [Datasource](docs/sections/datasource.md)
- [Connection](docs/sections/connection.md)
- [Transaction](docs/sections/transaction.md)
- [Command](docs/sections/command.md)
- [Reader](docs/sections/reader.md)
- [Repositories](docs/sections/repository.md)
  - [Readonly Repository](docs/sections/readonly-repository.md)
  - [CRUD Repository](docs/sections/crud-repository.md)
  - [Bulk Repository](docs/sections/bulk-repository.md)
  - [Repository Factories](docs/sections/repository-factories.md)
- [Mappers](docs/sections/mappers.md)
  - [Identity Mapper](docs/sections/identity-mapper.md)
  - [Dictionary Mapper](docs/sections/dictionary-mapper.md)
  - [Pluralizer Mapper](docs/sections/pluralizer-mapper.md)
  - [Change Casing Mapper](docs/sections/change-casing-mapper.md)
  - [Transform Mapper](docs/sections/transform-mapper.md)
  - [Flat To Nested Mapper](docs/sections/flat-to-nested-mapper.md)
- [Type Converters](docs/sections/type-converters.md)
  - [Metadata Row Type Converter](docs/sections/metadata-row-type-converter.md)
- [Statements](docs/sections/statements.md)
  - [Native](docs/sections/native.md)
  - [Select Statement](docs/sections/select-statement.md)
  - [Insert Statement](docs/sections/insert-statement.md)
  - [Update Statement](docs/sections/update-statement.md)
  - [Delete Statement](docs/sections/delete-statement.md)
  - [Create Table Statement](docs/sections/create-table-statement.md)
  - [Create Index Statement](docs/sections/create-index-statement.md)
  - [Alter Table Statement](docs/sections/alter-table-statement.md)
  - [Rebuild Table Statement](docs/sections/rebuild-table-statement.md)
  - [Drop Index Statement](docs/sections/drop-index-statement.md)
  - [Drop Trigger Statement](docs/sections/drop-trigger-statement.md)
  - [Execute Stored Procedure Statement](docs/sections/execute-stored-procedure-statement.md)
  - [Return Statement](docs/sections/return-statement.md)
  - [Where](docs/sections/where-clause.md)
  - [Expressions](docs/sections/expressions.md)
  - [Expression Evaluator](docs/sections/expression-evaluator.md)
- [Other](docs/sections/other.md)
  - [Datasource Factory](docs/sections/datasource-factory.md)
  - [Datasource URL](docs/sections/datasource-url.md)
- [Advanced](docs/sections/advanced.md)
  - [Enrichment](docs/sections/advanced.md#enrichment)
    - [IEnriched](docs/sections/i-enriched.md)
    - [Enrichment](docs/sections/enrichment.md)
    - [IReadonlyEnrichmentStrategy](docs/sections/i-readonly-enrichment-strategy.md)
    - [DefaultReadonlyEnrichmentStrategy](docs/sections/default-readonly-enrichment-strategy.md)
    - [HashsetOptimizedReadonlyEnrichmentStrategy](docs/sections/hashset-optimized-readonly-enrichment-strategy.md)
    - [LoadLevelOrderReadonlyEnrichmentStrategy](docs/sections/load-level-order-readonly-enrichment-strategy.md)
    - [NestedToObjectEnrichmentStrategy](docs/sections/nested-to-object-enrichment-strategy.md)
    - [FlatToNestedEnrichmentStrategy](docs/sections/flat-to-nested-enrichment-strategy.md)
    - [IWriteEnrichmentStrategy](docs/sections/i-write-enrichment-strategy.md)
    - [DefaultWriteEnrichmentStrategy](docs/sections/default-write-enrichment-strategy.md)
    - [LazyWriteEnrichmentStrategy](docs/sections/lazy-write-enrichment-strategy.md)
    - [CreateEnrichmentStrategy](docs/sections/create-enrichment-strategy.md)
    - [DefaultCreateEnrichmentStrategy](docs/sections/default-create-enrichment-strategy.md)
    - [UpdateEnrichmentStrategy](docs/sections/update-enrichment-strategy.md)
    - [DefaultUpdateEnrichmentStrategy](docs/sections/default-update-enrichment-strategy.md)
    - [CascadeDeleteUpdateEnrichmentStrategy](docs/sections/cascade-delete-update-enrichment-strategy.md)
    - [DeleteEnrichmentStrategy](docs/sections/delete-enrichment-strategy.md)
    - [CascadeDeleteEnrichmentStrategy](docs/sections/cascade-delete-enrichment-strategy.md)
  - [Bulk](docs/sections/advanced.md#bulk)
    - [IBulkWriteStrategy](docs/sections/i-bulk-write-strategy.md)
    - [SingleCommandIBulkWriteStrategy](docs/sections/single-command-i-bulk-write-strategy.md)
    - [BatchCommandIBulkWriteStrategy](docs/sections/batch-command-i-bulk-write-strategy.md)
    - [StoredProcedureBulkWriteStrategy](docs/sections/stored-procedure-bulk-write-strategy.md)

### Tools

- [Statement validator](docs/tools/statement-validator.md)
- [Generator tests](docs/tools/generator.md)

### Command Line (CLI)

- [Setup](docs/cli.md#setup)
- [Add](docs/cli.md#add)
- [Remove](docs/cli.md#remove)
- [Generate](docs/cli.md#generate)
- [Migrate](docs/cli.md#migrations)
- [.env](docs/cli.md#env)

### Writing Providers

- [Driver](docs/writing-providers.md)

### Advanced

- [Testing Skills](docs/skill-queries.md)
