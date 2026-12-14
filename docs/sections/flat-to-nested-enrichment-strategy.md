# FlatToNestedEnrichmentStrategy

Read fill that issues one parent-rooted join per [AddEnriched](./i-enriched.md) fill, then maps those flat rows onto nested child fields. The default mapper is [FlatToNestedMapper](./flat-to-nested-mapper.md) from the join [TypeMap](./flat-to-nested-mapper.md#typemap). An injected mapper maps the join rows to nested parents; `DestinationProperty` is copied onto the original parents by key.

[NestedToObjectEnrichmentStrategy](./nested-to-object-enrichment-strategy.md) still only collapses `sources` from a join the caller already ran.

## Classes

::: reference
### typescript
#### FlatToNestedEnrichmentStrategy

```typescript
class FlatToNestedEnrichmentStrategy<T extends object> extends DefaultReadonlyEnrichmentStrategy<T>
```

**Constructor**

##### new FlatToNestedEnrichmentStrategy(parent, mapper?)

Builds the join-and-collapse strategy. Omit `mapper` to use the default [FlatToNestedMapper](./flat-to-nested-mapper.md).

```typescript
constructor(parent: IReadonlyRepository<T>, mapper?: IMapper<Iterable<Row>, T[]>)
```

- `parent` — parent [IReadonlyRepository](./readonly-repository.md); the join `FROM` is this entity
- `mapper` — optional; maps join rows to nested `T`

**Returns** [FlatToNestedEnrichmentStrategy](#flattonestedenrichmentstrategy)

**Methods**

##### apply(via, enrichment, parents, sources?)

Joins the related table from the parent, collapses those rows, and sets `DestinationProperty` on `parents`.

```typescript
apply<TRelated extends object>(via: IReadonlyRepository<TRelated>, enrichment: Enrichment, parents: T[], sources?: (Row | undefined)[]): Promise<void>
```

- `via` — related [IReadonlyRepository](./readonly-repository.md)
- `enrichment` — [Enrichment](./enrichment.md)
- `parents` — parents to fill
- `sources` — optional source rows aligned with `parents`

**Returns** `Promise<void>`

### csharp
#### FlatToNestedEnrichmentStrategy

```csharp
public sealed class FlatToNestedEnrichmentStrategy<T> : DefaultReadonlyEnrichmentStrategy<T> where T : new()
```

**Constructor**

##### FlatToNestedEnrichmentStrategy(parent)

Builds the join-and-collapse strategy with the default [FlatToNestedMapper](./flat-to-nested-mapper.md).

```csharp
public FlatToNestedEnrichmentStrategy(IReadonlyRepository<T> parent)
```

- `parent` — parent [IReadonlyRepository](./readonly-repository.md); the join `FROM` is this entity

**Returns** [FlatToNestedEnrichmentStrategy](#flattonestedenrichmentstrategy)`<T>`

##### FlatToNestedEnrichmentStrategy(parent, mapper)

Builds the join-and-collapse strategy with an injected mapper.

```csharp
public FlatToNestedEnrichmentStrategy(IReadonlyRepository<T> parent, IMapper<IEnumerable<Row>, IReadOnlyList<T>> mapper)
```

- `parent` — parent [IReadonlyRepository](./readonly-repository.md); the join `FROM` is this entity
- `mapper` — maps join rows to nested `T`

**Returns** [FlatToNestedEnrichmentStrategy](#flattonestedenrichmentstrategy)`<T>`

**Methods**

##### Apply(via, enrichment, parents, sources)

Joins the related table from the parent, collapses those rows, and sets `DestinationProperty` on `parents`.

```csharp
public override Task Apply<TRelated>(IReadonlyRepository<TRelated> via, Enrichment enrichment, IList<T> parents, IReadOnlyList<Row?>? sources = null)
```

- `via` — related [IReadonlyRepository](./readonly-repository.md)
- `enrichment` — [Enrichment](./enrichment.md)
- `parents` — parents to fill
- `sources` — optional source rows aligned with `parents`

**Returns** `Task`

### rust
#### FlatToNestedEnrichmentStrategy

```rust
pub struct FlatToNestedEnrichmentStrategy
```

**Constructor**

##### new(parent)

Builds the join-and-collapse strategy with the default [FlatToNestedMapper](./flat-to-nested-mapper.md).

```rust
pub fn new(parent: Arc<dyn IReadonlyRepository>) -> Self
```

- `parent` — parent [IReadonlyRepository](./readonly-repository.md); the join `FROM` is this entity

**Returns** [FlatToNestedEnrichmentStrategy](#flattonestedenrichmentstrategy)

##### with_mapper(parent, mapper)

Builds the join-and-collapse strategy with an injected mapper.

```rust
pub fn with_mapper(parent: Arc<dyn IReadonlyRepository>, mapper: Arc<dyn Mapper<Vec<Row>, Vec<Row>> + Send + Sync>) -> Self
```

- `parent` — parent [IReadonlyRepository](./readonly-repository.md); the join `FROM` is this entity
- `mapper` — maps join rows to nested parents

**Returns** [FlatToNestedEnrichmentStrategy](#flattonestedenrichmentstrategy)

**Methods**

##### apply(via, enrichment, parents, sources)

Joins the related table from the parent, collapses those rows, and sets `DestinationProperty` on `parents`.

```rust
async fn apply(&self, via: Arc<dyn IReadonlyRepository>, enrichment: &Enrichment, parents: &mut Vec<Row>, sources: Option<&[Option<Row>]>) -> Result<()>
```

- `via` — related [IReadonlyRepository](./readonly-repository.md)
- `enrichment` — [Enrichment](./enrichment.md)
- `parents` — parents to fill
- `sources` — optional source rows aligned with `parents`

**Returns** `Result<()>`
:::

## Remarks

Pass it as the strategy on [IEnriched](./i-enriched.md). After the parent [Read](./readonly-repository.md) loads parents, each fill runs `SELECT` from the parent entity with a left join to that related table and `WHERE` parent key `IN`. The inner read uses [EnrichmentSelection.None](./readonly-repository.md#enrich) so registered fills do not recurse. One strategy instance may be passed to several `AddEnriched` calls; each `Apply` still joins that related table only. All-children cartesian joins stay [NestedToObjectEnrichmentStrategy](./nested-to-object-enrichment-strategy.md) plus a caller [SelectStatement](./select-statement.md). Zero parent keys issue zero queries. Linked fills inherit from [DefaultReadonlyEnrichmentStrategy](./default-readonly-enrichment-strategy.md).

## Examples

### Fill lists from a parent join

::: example
```csharp csharp/Datasources.Tests/ReadonlyRepositoryTests.cs#FlatToNestedFillsListsAndReadSingleIsEnriched
```
```rust rust/datasources/src/tests/flat_to_nested_enrichment_strategy.rs#fills_lists_and_read_single_is_enriched
```
```typescript typescript/datasources/src/ReadonlyRepository.test.ts#flat-to-nested-fills-lists-and-readsingle-is-enriched
```
:::
