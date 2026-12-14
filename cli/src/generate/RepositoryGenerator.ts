import type { ICasingStrategy } from "@deterministic-code/generators-common/casing-strategy";
import type { IDeterministic } from "@deterministic-code/deterministic-generators-common/parser";
import type { GenerateEntry } from "@deterministic-code/generators-common/generate-entry";
import { Paths, type TypeKind } from "@deterministic-code/generators-common/paths";
import { caseDirectories } from "./casing.ts";
import type { IRepositoryGenerator } from "./IRepositoryGenerator.ts";
import type { CacheCell } from "./cacheLookup.ts";
import type { SchemaColumn } from "./RepositoryModel.ts";
import {
  childField,
  children as childModels,
  dialectsOf,
  isLinked,
  isSelfVia,
  type PlannedEnrichment,
  type RepositoryModel,
  type RepositoryOptionsModel,
} from "./RepositoryModel.ts";

const languages: Record<string, () => Promise<IRepositoryGenerator>> = {
  csharp: () => import("./CSharpRepositoryGenerators.ts").then((mod) => mod.csharpRepositoryGenerators),
  rust: () => import("./RustRepositoryGenerators.ts").then((mod) => mod.rustRepositoryGenerators),
  typescript: () => import("./TypeScriptRepositoryGenerators.ts").then((mod) => mod.typescriptRepositoryGenerators),
};

export const languageOf = async (dialect: string): Promise<IRepositoryGenerator> => {
  const load = languages[dialect];
  if (load === undefined) throw new Error(`Unknown dialect: ${dialect}`);
  return load();
};

export abstract class RepositoryGenerator implements IRepositoryGenerator {
  abstract generate(models: RepositoryModel[], settings: Record<string, string>, spec: IDeterministic): GenerateEntry[];
  abstract generateSchema(
    models: RepositoryModel[],
    settings: Record<string, string>,
    spec: IDeterministic,
  ): GenerateEntry[];
  abstract readonly types: IRepositoryGenerator["types"];
  protected readonly paths = new Paths();

  protected schemaStem(specName: string): string {
    return `${specName}_schema`;
  }

  protected schemaFile(specName: string, casing: ICasingStrategy): string {
    return casing.convertFileName(this.schemaStem(specName));
  }

  protected schemaTypeName(specName: string, casing: ICasingStrategy): string {
    return casing.convertTypes(this.schemaStem(specName));
  }

  protected schemaFnName(specName: string, casing: ICasingStrategy): string {
    return casing.convertFields(this.schemaStem(specName));
  }

  protected schemaImport(specName: string, casing: ICasingStrategy): string {
    return `../${caseDirectories("schemas", casing)}/${this.schemaFile(specName, casing)}`;
  }

  protected schemaOf(model: RepositoryModel, casing: ICasingStrategy): Record<string, unknown> {
    return {
      schemaClass: this.schemaTypeName(model.specName, casing),
      schemaIdent: this.schemaFnName(model.specName, casing),
      schemaFn: this.schemaFnName(model.specName, casing),
      schema: this.schemaBag(model.schema),
    };
  }

  typesPrefix = (casing: ICasingStrategy, kind: TypeKind): string =>
    caseDirectories(this.paths.typesDir(kind), casing);

  protected quote(value: string): string {
    return value.replaceAll("\\", "\\\\").replaceAll("\"", "\\\"");
  }

  protected repositoryClass(specName: string, casing: ICasingStrategy): string {
    return casing.convertTypes(this.paths.repositoryStem(specName));
  }

  protected repositoryFile(specName: string, casing: ICasingStrategy): string {
    return casing.convertFileName(this.paths.repositoryStem(specName));
  }

  protected bindStem(specName: string): string {
    return this.paths.repositoryStem(specName).slice(0, -"_repository".length);
  }

  protected bindName(specName: string, casing: ICasingStrategy, as: "fields" | "types"): string {
    const stem = this.bindStem(specName);
    return as === "fields" ? casing.convertFields(stem) : casing.convertTypes(stem);
  }

  protected rowRepositoryStem(specName: string): string {
    return `${this.bindStem(specName)}_row_repository`;
  }

  protected readonlyRepositoryStem(specName: string): string {
    return `${this.bindStem(specName)}_readonly_repository`;
  }

  protected abstract cacheExpr(cell: CacheCell, settings: Record<string, string>): string;

  protected cacheBag(
    model: RepositoryModel,
    casing: ICasingStrategy,
    settings: Record<string, string>,
  ): Record<string, unknown> | undefined {
    if (model.cacheRows === undefined) return undefined;
    const fields = new Map<string, { field: string; property: string }>();
    const rows = model.cacheRows.map((row, ri) => ({
      cells: row.map((cell, i) => {
        const property = casing.convertFields(cell.field);
        fields.set(property, { field: cell.field, property });
        return {
          property,
          literal: this.cacheExpr(cell, settings),
          comma: i > 0 ? {} : undefined,
        };
      }),
      comma: ri > 0 ? {} : undefined,
    }));
    return {
      rows,
      entity: `${model.typeHome === "view" ? "Backend.Types.View" : "Backend.Types.Datasource"}.${model.typeName}`,
      typeName: model.typeName,
      className: this.repositoryClass(model.specName, casing),
      entityType: model.typeName,
      fields: [...fields.values()].map((item, i) => ({
        field: item.field,
        property: item.property,
        yamlAlias: item.field !== item.property ? { field: item.field } : undefined,
        comma: i > 0 ? {} : undefined,
      })),
    };
  }

  protected listed(names: string[]): Array<{ name: string; comma?: Record<string, never> }> {
    return names.map((name, index) => ({ name: this.quote(name), comma: index > 0 ? {} : undefined }));
  }

  protected pairList(pairs: Array<{ from: string; to: string }>): string {
    return `[${pairs.map((pair) => `["${this.quote(pair.from)}", "${this.quote(pair.to)}"]`).join(", ")}]`;
  }

  protected schemaBag(pairs: SchemaColumn[]): Record<string, unknown>[] {
    return pairs.map((column, index) => ({
      from: this.quote(column.from),
      name: this.quote(column.from),
      type: this.quote(column.type),
      to: this.quote(column.type),
      nullable: column.nullable ? {} : undefined,
      hasDefault: column.hasDefault ? {} : undefined,
      isId: column.isId ? {} : undefined,
      first: index === 0 ? {} : undefined,
      last: index === pairs.length - 1 ? {} : undefined,
      comma: index > 0 ? {} : undefined,
    }));
  }

  protected optionsOf(model: RepositoryOptionsModel & { typeName: string }): Record<string, unknown> {
    return {
      table: this.quote(model.table),
      ids: this.listed(model.ids),
      readProperties: this.listed(model.readProperties),
      createProperties: this.listed(model.createProperties),
      updateProperties: this.listed(model.updateProperties),
      propertyMappings: model.propertyMappings.map((pair, index) => ({
        from: this.quote(pair.from),
        to: this.quote(pair.to),
        first: index === 0 ? {} : undefined,
        last: index === model.propertyMappings.length - 1 ? {} : undefined,
        comma: index > 0 ? {} : undefined,
      })),
      entityPairs: this.pairList([{ from: model.typeName, to: model.table }]),
      mappingPairs: this.pairList(model.propertyMappings),
    };
  }

  protected dialectsBag(model: RepositoryModel): Record<string, unknown>[] {
    return dialectsOf(model).map(([engine, planned]) => ({
      engine: this.quote(engine),
      ...this.optionsOf({ typeName: model.typeName, ...planned }),
      schema: this.schemaBag(model.schema),
    }));
  }

  protected enrichmentOf(item: PlannedEnrichment, casing: ICasingStrategy, specName?: string): Record<string, unknown> {
    return {
      destination: this.quote(item.destination),
      destinationIdent: item.destination,
      source: this.quote(item.source),
      relatedKey: this.quote(item.relatedKey),
      relatedProperty: item.relatedProperty === undefined ? undefined : this.quote(item.relatedProperty),
      dictionaryKey: item.dictionaryKey === undefined ? undefined : this.quote(item.dictionaryKey),
      composite: item.keys !== undefined && item.keys.length > 1 ? {} : undefined,
      keyPairs:
        item.keys !== undefined && item.keys.length > 1
          ? item.keys.map((pair, index) => ({
              source: this.quote(pair.source),
              related: this.quote(pair.relatedKey),
              comma: index > 0 ? {} : undefined,
            }))
          : undefined,
      via: childField(casing, item.via),
      viaType: item.viaType,
      object: item.kind === "object" ? {} : undefined,
      self: isSelfVia(item, specName) && item.kind === "object" ? {} : undefined,
      dictionary: item.kind === "dictionary" ? {} : undefined,
      list: item.kind === "list" || item.kind === "linked" || item.kind === "tree" || item.kind === "graph" ? {} : undefined,
      tree: item.kind === "tree" ? {} : undefined,
      graph: item.kind === "graph" ? {} : undefined,
      parentFk: item.parentFk === undefined ? undefined : this.quote(item.parentFk),
      relatedFk: item.relatedFk === undefined ? undefined : this.quote(item.relatedFk),
      link: item.link === undefined ? undefined : childField(casing, item.link),
      linkClass: item.link === undefined ? undefined : this.repositoryClass(item.link, casing),
      linkType: item.linkType,
      linked: isLinked(item)
        ? {
            link: childField(casing, item.link),
            parentFk: this.quote(item.parentFk),
            relatedFk: this.quote(item.relatedFk),
          }
        : undefined,
    };
  }

  protected writeOf(model: RepositoryModel, casing: ICasingStrategy): Record<string, unknown> {
    const graph = model.enrichments.find((item) => item.kind === "graph");
    return {
      treeWrite: !model.readonly && model.enrichments.some((item) => item.kind === "tree") ? {} : undefined,
      graphWrite:
        !model.readonly && graph?.link !== undefined
          ? {
              link: childField(casing, graph.link),
              linkClass: this.repositoryClass(graph.link, casing),
              linkType: graph.linkType,
            }
          : undefined,
    };
  }

  protected childrenOf(model: RepositoryModel, casing: ICasingStrategy): Array<{ specName: string; typeName: string; className: string; field: string }> {
    return childModels(model).map((child) => ({
      specName: child.specName,
      typeName: child.typeName,
      className: this.repositoryClass(child.specName, casing),
      field: childField(casing, child.specName),
    }));
  }
}
