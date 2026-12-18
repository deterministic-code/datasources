import { BatchDeleteEnrichmentStrategy } from "./BatchDeleteEnrichmentStrategy.ts";
import { BatchUpdateEnrichmentStrategy } from "./BatchUpdateEnrichmentStrategy.ts";
import type { CreateEnrichmentStrategy } from "./CreateEnrichmentStrategy.ts";
import { DatasourceError } from "./DatasourceError.ts";
import { DefaultCreateEnrichmentStrategy } from "./DefaultCreateEnrichmentStrategy.ts";
import { EnrichmentPropertyType } from "./EnrichmentPropertyType.ts";
import type { ICRUDRepository } from "./ICRUDRepository.ts";
import type { Response } from "./Response.ts";
import { enrichmentsOf } from "./ReadonlyRepository.ts";
import type { IRepositoryTree } from "./IRepositoryTree.ts";
import type { IWriteEnrichmentStrategy } from "./IWriteEnrichmentStrategy.ts";
import type { Schema } from "./Schema.ts";
import type { StoredEnrichment } from "./StoredEnrichment.ts";
import type { Scalar } from "./builders/Scalar.ts";
import type { TypeConverter } from "./converters/TypeConverter.ts";
import type { Cells } from "./converters/Value.ts";
import type { DeleteEnrichmentStrategy } from "./DeleteEnrichmentStrategy.ts";
import type { UpdateEnrichmentStrategy } from "./UpdateEnrichmentStrategy.ts";
import type { WriteMode } from "./WriteMode.ts";

const unloaded = <TParent>(parent: TParent, into: string): boolean => {
  const value = (parent as never as Record<string, Scalar | object>)[into];
  return value === undefined || value === null;
};

const childWriter = <TParent, TRelated>(entry: StoredEnrichment<TParent, TRelated>, into: string): ICRUDRepository<TRelated> => {
  if (entry.persist) return entry.persist;
  throw new DatasourceError(`Deep write requires a CRUD repository for "${into}"`);
};

const linkWriter = <TParent, TRelated, TLink>(
  entry: StoredEnrichment<TParent, TRelated, TLink>,
  into: string,
): ICRUDRepository<TLink> => {
  if (entry.link) return entry.link;
  throw new DatasourceError(`Deep write requires a CRUD repository for "${into}"`);
};

const dispatch = (mode: string, runs: Record<WriteMode, () => Promise<void>>): Promise<void> =>
  (runs[mode as WriteMode] ??
    (() => {
      throw new DatasourceError("Unknown persist mode");
    }))();

export class DefaultWriteEnrichmentStrategy<T> implements IWriteEnrichmentStrategy<T> {
  protected skipUnloaded = false;
  readonly useTransaction: boolean;
  private readonly createStrategy: CreateEnrichmentStrategy<T>;
  private readonly deleteStrategy: DeleteEnrichmentStrategy<T>;
  private readonly updateStrategy: UpdateEnrichmentStrategy<T>;

  constructor(
    deleteStrategy: DeleteEnrichmentStrategy<T> = new BatchDeleteEnrichmentStrategy<T>(),
    updateStrategy: UpdateEnrichmentStrategy<T> = new BatchUpdateEnrichmentStrategy<T>(),
    createStrategy: CreateEnrichmentStrategy<T> = new DefaultCreateEnrichmentStrategy<T>(),
    useTransaction = false,
  ) {
    this.deleteStrategy = deleteStrategy;
    this.updateStrategy = updateStrategy;
    this.createStrategy = createStrategy;
    this.useTransaction = useTransaction;
  }

  resolveLookups = async (tree: IRepositoryTree, items: T[], record: Cells, schema: Schema): Promise<void> => {
    const entries = enrichmentsOf<T>(tree.parent.value);
    if (entries) await this.createStrategy.resolveLookups(entries, items, record, schema);
  };

  lookup = async (
    tree: IRepositoryTree,
    items: T[],
    record: Cells,
    schema: Schema,
    column: (property: string) => string,
  ): Promise<void> => {
    const entries = enrichmentsOf<T>(tree.parent.value);
    if (entries) await this.createStrategy.lookup(entries, items, record, schema, column);
  };

  lookupRow = async (
    tree: IRepositoryTree,
    item: T,
    schema: Schema,
    column: (property: string) => string,
    objects: TypeConverter<T, Cells>,
    rows?: TypeConverter<Cells, Cells>,
  ): Promise<Cells> => {
    const record = objects.reverseConvert(item);
    await this.lookup(tree, [item], record, schema, column);
    return rows ? rows.reverseConvert(record) : record;
  };

  sources = (tree: IRepositoryTree, column: (property: string) => string): Set<string> => {
    const entries = enrichmentsOf<T>(tree.parent.value);
    return entries ? this.createStrategy.sources(entries, column) : new Set();
  };

  destination = (tree: IRepositoryTree, name: string): boolean => {
    const entries = enrichmentsOf<T>(tree.parent.value);
    return !!entries && this.createStrategy.destination(entries, name);
  };

  persist = async (tree: IRepositoryTree, items: T[], mode: WriteMode): Promise<void> => {
    await this.walk(tree.parent.value, items, mode);
  };

  persistBulk = async (tree: IRepositoryTree, items: T[], mode: WriteMode): Promise<void> => {
    if (mode === "delete") return this.persist(tree, items, mode);
    await this.walkBulk(tree.parent.value, items, mode);
  };

  private walk = async (host: object, parents: T[], mode: WriteMode): Promise<void> => {
    const entries = enrichmentsOf<T>(host);
    if (!entries) return;
    for (const entry of entries) await this.persistEntry(entry, parents, mode);
  };

  private walkBulk = async (host: object, parents: T[], mode: WriteMode): Promise<void> => {
    const entries = enrichmentsOf<T>(host);
    if (!entries) return;
    for (const entry of entries) await this.persistEntryBulk(entry, parents, mode);
  };

  private persistEntryBulk = async (
    entry: StoredEnrichment<T>,
    parents: T[],
    mode: WriteMode,
  ): Promise<void> => {
    const enrichment = entry.enrichment;
    const type = enrichment.type ?? EnrichmentPropertyType.Object;
    if (type === EnrichmentPropertyType.Custom)
      throw new DatasourceError(`Unsupported enrichment type "${type}"`);
    if (enrichment.association && entry.link) {
      const writer = linkWriter(entry, enrichment.destinationProperty);
      if (mode === "update") {
        const linked = parents.filter((parent) => !this.skip(parent, enrichment.destinationProperty, mode));
        if (linked.length > 0) await this.updateStrategy.updateLinkedBatch(writer, enrichment, linked);
        return;
      }
      for (const parent of parents) {
        if (this.skip(parent, enrichment.destinationProperty, mode)) continue;
        await dispatch(mode, {
          create: () => this.createStrategy.createLinked(writer, enrichment, parent),
          update: () => this.updateStrategy.updateLinked(writer, enrichment, parent),
          delete: () => this.deleteStrategy.deleteLinked(writer, enrichment, parent),
        });
      }
      return;
    }
    if (type === EnrichmentPropertyType.List && enrichment.relatedProperty) return;
    if (type !== EnrichmentPropertyType.List && type !== EnrichmentPropertyType.Dictionary) return;
    const writer = childWriter(entry, enrichment.destinationProperty);
    const ready = parents.filter((parent) => !this.skip(parent, enrichment.destinationProperty, mode));
    const first = ready[0];
    const children =
      first === undefined ? [] : [...this.createStrategy.collectChildren(writer, enrichment, first)];
    for (let index = 1; index < ready.length; index++)
      children.push(...this.createStrategy.collectChildren(writer, enrichment, ready[index]!));
    if (children.length === 0) return;
    const bulk = writer as ICRUDRepository<typeof children[number]> & {
      createBulk?: (items: typeof children) => Promise<typeof children>;
      updateBulk?: (items: typeof children) => Promise<Response>;
    };
    if (mode === "create") {
      if (bulk.createBulk) await bulk.createBulk(children);
      else for (const child of children) await writer.create(child);
      return;
    }
    if (bulk.updateBulk) await bulk.updateBulk(children);
    else await this.updateStrategy.updateChildrenBatch(writer, enrichment, ready);
  };

  private persistEntry = async (
    entry: StoredEnrichment<T>,
    parents: T[],
    mode: WriteMode,
  ): Promise<void> => {
    const enrichment = entry.enrichment;
    const type = enrichment.type ?? EnrichmentPropertyType.Object;
    if (type === EnrichmentPropertyType.Custom)
      throw new DatasourceError(`Unsupported enrichment type "${type}"`);
    if (enrichment.association && entry.link) {
      const writer = linkWriter(entry, enrichment.destinationProperty);
      const ready = parents.filter((parent) => !this.skip(parent, enrichment.destinationProperty, mode));
      if (ready.length === 0) return;
      await dispatch(mode, {
        create: async () => {
          for (const parent of ready) await this.createStrategy.createLinked(writer, enrichment, parent);
        },
        update: () => this.updateStrategy.updateLinkedBatch(writer, enrichment, ready),
        delete: () => this.deleteStrategy.deleteLinkedBatch(writer, enrichment, ready),
      });
      return;
    }
    if (type === EnrichmentPropertyType.List && enrichment.relatedProperty) return;
    if (type !== EnrichmentPropertyType.List && type !== EnrichmentPropertyType.Dictionary) return;
    const writer = childWriter(entry, enrichment.destinationProperty);
    const pending = parents.filter((parent) => !this.skip(parent, enrichment.destinationProperty, mode));
    if (pending.length === 0) return;
    await dispatch(mode, {
      create: async () => {
        for (const parent of pending) await this.createStrategy.createChildren(writer, enrichment, parent);
      },
      update: () => this.updateStrategy.updateChildrenBatch(writer, enrichment, pending),
      delete: () => this.deleteStrategy.deleteChildrenBatch(writer, enrichment, pending, async () => {}),
    });
  };

  private skip = (parent: T, into: string, mode: string): boolean =>
    this.skipUnloaded && mode !== "delete" && unloaded(parent, into);
}
