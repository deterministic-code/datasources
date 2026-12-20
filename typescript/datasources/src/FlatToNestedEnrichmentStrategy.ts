import type { Constructable } from "./converters/Constructable.ts";
import type { Value } from "./converters/Value.ts";
import { collectAsync } from "./collectAsync.ts";
import { DefaultReadonlyEnrichmentStrategy } from "./DefaultReadonlyEnrichmentStrategy.ts";
import type { Enrichment } from "./Enrichment.ts";
import { EnrichmentPropertyType } from "./EnrichmentPropertyType.ts";
import { EnrichmentSelection } from "./EnrichmentSelection.ts";
import type { IMapper } from "./mappers/IMapper.ts";
import type { TypeMap } from "./mappers/TypeMap.ts";
import { NestedToObjectEnrichmentStrategy } from "./NestedToObjectEnrichmentStrategy.ts";
import type { IReadonlyEnrichmentStrategy } from "./IReadonlyEnrichmentStrategy.ts";
import type { IReadonlyRepository } from "./IReadonlyRepository.ts";
import type { Row } from "./Row.ts";
import type { Schema } from "./Schema.ts";
import { idsFromSchema } from "./identity.ts";
import { NestedSelectBuilder } from "./statements/NestedSelectBuilder.ts";
import type { NestedSelectStatement } from "./statements/NestedSelectStatement.ts";
import { Operator, Where } from "./statements/index.ts";

export class FlatToNestedEnrichmentStrategy<T extends object> extends DefaultReadonlyEnrichmentStrategy<T> {
  constructor(
    private readonly parent: IReadonlyRepository<T>,
    private readonly mapper?: IMapper<Iterable<Row>, T[]>,
  ) {
    super();
  }

  override async apply<TRelated extends object>(
    via: IReadonlyRepository<TRelated>,
    enrichment: Enrichment,
    parents: T[],
    sources?: (Row | undefined)[],
  ): Promise<void> {
    const keys = this.distinctKeys(parents, sources, enrichment);
    if (keys.length === 0) return;
    const nested = this.join(via, enrichment, keys);
    const collapse: IReadonlyEnrichmentStrategy<T> = this.mapper
      ? new MapJoinRows(this.mapper)
      : new NestedToObjectEnrichmentStrategy<T>(nested.map as TypeMap<T>);
    const loaded = await collectAsync(
      this.parent.read(nested.select, undefined, {
        enrich: EnrichmentSelection.none,
        enrichment: collapse,
      }),
    );
    this.assign(enrichment, parents, sources, loaded);
  }

  private join<TRelated extends object>(
    via: IReadonlyRepository<TRelated>,
    enrichment: Enrichment,
    keys: Value[],
  ): NestedSelectStatement {
    const parentName = this.parent.type.name;
    const relatedName = via.type.name;
    const related = withJoin(columns(via.type, via.schema), enrichment);
    const childKey = childKeyOf(via, enrichment, related);
    const list =
      enrichment.type === EnrichmentPropertyType.List || enrichment.type === EnrichmentPropertyType.Dictionary;
    return new NestedSelectBuilder().build(
      {
        name: parentName,
        key: enrichment.sourceProperty,
        properties: columns(this.parent.type, this.parent.schema),
        relations: [
          {
            name: enrichment.destinationProperty,
            kind:
              enrichment.type === EnrichmentPropertyType.Dictionary
                ? "dictionary"
                : list
                  ? "list"
                  : "object",
            from: enrichment.sourceProperty,
            to: enrichment.relatedKey,
            value: enrichment.relatedProperty,
            target: {
              name: relatedName,
              key: childKey,
              properties: related,
              relations: [],
            },
          },
        ],
      },
      { where: new Where(new Operator.In(`${parentName}.${enrichment.sourceProperty}`, keys)) },
    );
  }

  private assign(enrichment: Enrichment, parents: T[], sources: (Row | undefined)[] | undefined, loaded: T[]): void {
    const byKey = new Map<string, T>();
    for (const item of loaded) {
      const key = this.matchKey(item, enrichment);
      if (key !== undefined) byKey.set(key, item);
    }
    for (const [index, parent] of parents.entries()) {
      const key = this.matchKey(parent, enrichment, sources, index);
      if (key === undefined) continue;
      const nested = byKey.get(key);
      if (nested) {
        Object.assign(parent, {
          [enrichment.destinationProperty]: this.props(nested)[enrichment.destinationProperty],
        });
        continue;
      }
      if (enrichment.type === EnrichmentPropertyType.List)
        Object.assign(parent, { [enrichment.destinationProperty]: [] });
    }
  }
}

class MapJoinRows<T extends object> extends DefaultReadonlyEnrichmentStrategy<T> {
  constructor(private readonly mapper: IMapper<Iterable<Row>, T[]>) {
    super();
  }

  override apply<TRelated extends object>(
    _via: IReadonlyRepository<TRelated>,
    _enrichment: Enrichment,
    parents: T[],
    sources?: (Row | undefined)[],
  ): Promise<void> {
    parents.length = 0;
    for (const item of this.mapper.map(rows(sources))) parents.push(item);
    return Promise.resolve();
  }
}

function* rows(sources?: (Row | undefined)[]): Iterable<Row> {
  for (const source of sources ?? []) if (source) yield source;
}

const childKeyOf = <TRelated extends object>(
  via: IReadonlyRepository<TRelated>,
  enrichment: Enrichment,
  related: string[],
): string => {
  if (enrichment.type === EnrichmentPropertyType.Dictionary && enrichment.dictionaryKey)
    return enrichment.dictionaryKey;
  const fromSchema = idsFromSchema(via.schema).find((name) => related.includes(name));
  if (fromSchema !== undefined) return fromSchema;
  return idsOf(via).find((name) => related.includes(name)) ?? enrichment.relatedKey;
};

const idsOf = <TRelated extends object>(repo: IReadonlyRepository<TRelated>): readonly string[] => {
  if (!("ids" in repo)) return [];
  const ids = (repo as { ids: unknown }).ids;
  return Array.isArray(ids) ? ids : [];
};

const withJoin = (related: string[], enrichment: Enrichment): string[] => {
  const names = [...related];
  const add = (name?: string) => {
    if (name && !names.includes(name)) names.push(name);
  };
  add(enrichment.relatedKey);
  if (enrichment.type === EnrichmentPropertyType.Dictionary) {
    add(enrichment.dictionaryKey);
    add(enrichment.relatedProperty);
  }
  return names;
};

const columns = (type: Constructable, schema: Schema): string[] => {
  const named = Object.keys(schema.columns);
  if (named.length > 0) return named;
  const sample = new type() as Record<string, unknown>;
  return Object.keys(sample).filter((name) => scalar(sample[name]));
};

const scalar = (value: unknown): boolean =>
  value == null ||
  typeof value === "string" ||
  typeof value === "number" ||
  typeof value === "boolean" ||
  typeof value === "bigint" ||
  value instanceof Date;
