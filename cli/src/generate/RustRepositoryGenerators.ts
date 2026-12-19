import { generate as datasource } from "@deterministic-code/rust-generators/generate-datasource-types";
import { generate as views } from "@deterministic-code/rust-generators/generate-view-types";
import { defaultValueConverter, qualifyRustPath } from "@deterministic-code/rust-generators/deterministic-type-converter";
import { createCasingStrategy, type ICasingStrategy } from "@deterministic-code/generators-common/casing-strategy";
import { authoredViewTypesOf, datasourceTypesOf } from "@deterministic-code/generators-common/spec-types";
import type { IDeterministic } from "@deterministic-code/deterministic-generators-common/parser";
import { fill } from "@deterministic-code/generators-common/fill";
import { content, type GenerateEntry } from "@deterministic-code/generators-common/generate-entry";
import type { TypeKind } from "@deterministic-code/generators-common/paths";
import { convertCacheExpr, type CacheCell } from "./cacheLookup.ts";
import { dialectsOf, isGraph, isLinked, isSelfVia, type RepositoryModel } from "./RepositoryModel.ts";
import { RepositoryGenerator } from "./RepositoryGenerator.ts";
import { caseDirectories } from "./casing.ts";
import { crateModTmpl, modTmpl, registryTmpl, repositoryTmpl, schemaObjectsTmpl, schemaTmpl, schemaModTmpl } from "./templates/rust.ts";

class RustRepositoryGenerators extends RepositoryGenerator {
  readonly types = { datasource, views };

  generateSchema(models: RepositoryModel[], settings: Record<string, string>, _spec: IDeterministic): GenerateEntry[] {
    const casing = createCasingStrategy("rust", settings);
    const mods = models.map((model) => ({
      ...this.mod(this.schemaFile(model.specName, casing)),
      schemaFn: this.schemaFnName(model.specName, casing),
    }));
    return [
      ...models.map((model) =>
        content(`${this.schemaFile(model.specName, casing)}.rs`, fill(schemaTmpl, this.schemaOf(model, casing))),
      ),
      content("mod.rs", fill(schemaModTmpl, { mods, allowNonSnakeCase: this.allowNonSnakeCase(mods) })),
    ];
  }

  generate(models: RepositoryModel[], settings: Record<string, string>, spec: IDeterministic): GenerateEntry[] {
    const casing = createCasingStrategy("rust", settings);
    const typeStems = this.typeMods(spec, casing);
    const mods = [...models.map((model) => this.mod(this.repositoryFile(model.specName, casing))), this.mod(casing.convertFileName("repository_registry"))];
    return [
      ...models.map((model) => content(`${this.repositoryFile(model.specName, casing)}.rs`, fill(repositoryTmpl, this.repository(model, spec, casing, settings)))),
      content(`${casing.convertFileName("repository_registry")}.rs`, fill(registryTmpl, this.registry(models, casing, spec))),
      content("mod.rs", fill(modTmpl, { mods, allowNonSnakeCase: this.allowNonSnakeCase(mods) })),
      content("../mod.rs", fill(crateModTmpl, { typeStems, kinds: this.kindMods(typeStems), registryIdent: this.ident(casing.convertFileName("repository_registry")), allowNonSnakeCase: this.allowNonSnakeCase(typeStems), services: {} })),
      content("../services/mod.rs", fill(modTmpl, { mods: [] })),
      content("../schema_objects.rs", fill(schemaObjectsTmpl, this.schemaTypes(models, spec))),
    ];
  }

  protected cacheExpr(cell: CacheCell, settings: Record<string, string>): string {
    const expr = convertCacheExpr(defaultValueConverter, cell.type, cell.value, "None");
    if (expr === "None") return "None";
    const qualified = qualifyRustPath(settings, expr);
    return cell.nullable ? `Some(${qualified})` : qualified;
  }

  private repository(model: RepositoryModel, spec: IDeterministic, casing: ICasingStrategy, settings: Record<string, string>): Record<string, unknown> {
    const child = this.childrenOf(model, casing).map((item, index) => ({
      ...item,
      module: this.ident(this.repositoryFile(item.specName, casing)),
      repoFn: casing.convertFields(this.paths.repositoryStem(item.specName)),
      rowFn: casing.convertFields(this.rowRepositoryStem(item.specName)),
      comma: index > 0 ? {} : undefined,
    }));
    const enrichments = model.enrichments.map((item) => this.enrichmentOf(item, casing, model.specName));
    const dialects = dialectsOf(model).map(([engine, planned]) => ({
      engine: this.quote(engine),
      ...this.optionsOf({ typeName: model.typeName, ...planned }),
      schema: this.schemaBag(model.schema),
    }));
    const vias = new Map<string, string>();
    for (const item of model.enrichments) {
      if (!isSelfVia(item, model.specName)) vias.set(item.via, item.viaType);
      if (isGraph(item) || isLinked(item)) vias.set(item.link, item.linkType);
    }
    const rowEntity = this.isRustEnum(spec, model.specName);
    return {
      typeName: model.typeName,
      entityType: rowEntity ? "datasources::Row" : model.typeName,
      readonly: model.readonly ? {} : undefined,
      typed: rowEntity ? undefined : {},
      className: this.repositoryClass(model.specName, casing),
      cache: this.cacheBag(model, casing, settings),
      repoFn: casing.convertFields(this.paths.repositoryStem(model.specName)),
      rowFn: casing.convertFields(this.rowRepositoryStem(model.specName)),
      readonlyFn: casing.convertFields(this.readonlyRepositoryStem(model.specName)),
      child,
      childFields: child.length === 0 ? "" : `, ${child.map((item) => item.field).join(", ")}`,
      shareConnection: child.length === 0 && !model.enrichments.some((item) => isSelfVia(item, model.specName)) ? undefined : {},
      enrichments,
      hasEnrichments: enrichments.length === 0 ? undefined : {},
      hasLinked: model.enrichments.some((item) => item.kind === "linked" || item.kind === "graph") ? {} : undefined,
      hasTree: model.enrichments.some((item) => item.kind === "tree") ? {} : undefined,
      hasGraph: model.enrichments.some((item) => item.kind === "graph" || item.kind === "linked") ? {} : undefined,
      ...this.writeOf(model, casing),
      hasSelfVia: model.enrichments.some((item) => isSelfVia(item, model.specName)) ? {} : undefined,
      setup: enrichments.length === 0 ? undefined : {},
      builder: dialects.length === 0 ? undefined : { dialects },
      schema: this.schemaBag(model.schema),
      ...this.schemaOf(model, casing),
      readonlyChildren: [...vias].map(([specName]) => ({
        field: child.find((item) => item.specName === specName)?.field,
        module: this.ident(this.repositoryFile(specName, casing)),
        className: this.repositoryClass(specName, casing),
        rowFn: casing.convertFields(this.rowRepositoryStem(specName)),
      })),
      ...this.optionsOf(model),
    };
  }

  private registry(models: RepositoryModel[], casing: ICasingStrategy, spec: IDeterministic): Record<string, unknown> {
    const imports = models.filter((model) => !this.isRustEnum(spec, model.specName));
    return {
      imports: imports.map((model) => ({ typeName: model.typeName })),
      models: models.map((model, index) => ({
        typeName: model.typeName,
        entityType: this.isRustEnum(spec, model.specName) ? "datasources::Row" : model.typeName,
        className: this.repositoryClass(model.specName, casing),
        readonly: model.readonly ? {} : undefined,
        plural: this.bindName(model.specName, casing, "fields"),
        module: this.ident(this.repositoryFile(model.specName, casing)),
        repoFn: casing.convertFields(this.paths.repositoryStem(model.specName)),
        readonlyFn: casing.convertFields(this.readonlyRepositoryStem(model.specName)),
        comma: index > 0 ? {} : undefined,
      })),
    };
  }

  private schemaTypes(models: RepositoryModel[], spec: IDeterministic): Record<string, unknown> {
    const enumNames = new Set(
      spec.types.filter((type) => (type.union ?? []).length > 0 && type.inherits === undefined).map((type) => type.name),
    );
    const names = new Set<string>();
    for (const model of models) {
      if (!enumNames.has(model.specName)) names.add(model.typeName);
      for (const item of model.enrichments) {
        if (
          (item.kind === "list" || item.kind === "linked" || item.kind === "tree" || item.kind === "graph") &&
          !enumNames.has(item.via)
        )
          names.add(item.viaType);
        if (item.kind === "dictionary" && item.relatedProperty === undefined && !enumNames.has(item.via)) {
          names.add(item.viaType);
          if (item.payloadType !== undefined) names.add(item.payloadType);
        }
      }
    }
    const byType = new Map(models.map((model) => [model.typeName, model]));
    return {
      schemaTypes: [...names].map((name) => {
        const model = byType.get(name);
        const specType = spec.types.find((type) => type.name === model?.specName);
        const tableAndView =
          specType?.tags.includes("datasource_type") === true && specType?.tags.includes("view_type") === true;
        const columns = (model?.schema ?? []).flatMap((column) => {
          const helper = assignHelper(column.type, column.nullable);
          return helper === undefined ? [] : [{ field: column.from, helper }];
        });
        const payloads = (model?.typeHome === "view" && !tableAndView ? model.enrichments : [])
          .filter(
            (item) =>
              item.kind === "list" ||
              item.kind === "linked" ||
              item.kind === "tree" ||
              item.kind === "graph" ||
              item.kind === "dictionary",
          )
          .map((item) => ({
            dest: item.destination,
            viaType: item.payloadType ?? item.viaType,
            list:
              item.kind === "list" || item.kind === "linked" || item.kind === "tree" || item.kind === "graph"
                ? {}
                : undefined,
            dictString: item.kind === "dictionary" && item.relatedProperty !== undefined ? {} : undefined,
            dictObject: item.kind === "dictionary" && item.relatedProperty === undefined ? {} : undefined,
          }));
        return {
          name,
          columns,
          assign: columns.length === 0 ? undefined : {},
          payloads,
          hasPayloads: payloads.length === 0 ? undefined : {},
        };
      }),
    };
  }

  private isRustEnum(spec: IDeterministic, specName: string): boolean {
    const type = spec.types.find((item) => item.name === specName);
    return type !== undefined && (type.union ?? []).length > 0 && type.inherits === undefined;
  }

  private ident(stem: string): string {
    return /^[A-Za-z_][A-Za-z0-9_]*$/.test(stem) ? stem : stem.replaceAll("-", "_");
  }

  private allowNonSnakeCase(mods: { ident: string }[]): Record<string, never> | undefined {
    return mods.some((mod) => !/^[a-z][a-z0-9_]*$/.test(mod.ident)) ? {} : undefined;
  }

  private mod(stem: string): Record<string, unknown> {
    const ident = this.ident(stem);
    return { stem, ident, path: ident === stem ? undefined : {} };
  }

  private kindMods(typeStems: Record<string, unknown>[]): Record<string, unknown>[] {
    const byKind = new Map<string, { ident: string }[]>();
    for (const item of typeStems) {
      const kind = item.kind;
      if (typeof kind !== "string") continue;
      const idents = byKind.get(kind) ?? [];
      idents.push({ ident: String(item.ident) });
      byKind.set(kind, idents);
    }
    return [...byKind].map(([kind, idents]) => ({ kind, idents }));
  }

  private typeMods(spec: IDeterministic, casing: ICasingStrategy): Record<string, unknown>[] {
    const authored = new Map(spec.types.map((type) => [type.name, type]));
    const datasourceNames = new Set(datasourceTypesOf(spec).map((type) => type.name));
    const viewRow = (name: string): boolean => {
      const type = authored.get(name);
      const parent = authored.get(type?.inherits ?? "");
      return parent?.tags.includes("view_type") === true;
    };
    const types = [
      ...datasourceTypesOf(spec).map((type) => ({ name: type.name, kind: "datasource" as TypeKind })),
      ...authoredViewTypesOf(spec)
        .filter((type) => !datasourceNames.has(type.name) || viewRow(type.name))
        .map((type) => ({ name: type.name, kind: "view" as TypeKind })),
    ];
    const stems = types.map((type) => ({
      ...type,
      stem: casing.convertFileName(this.paths.typeStem(type.name)),
    }));
    const counts = new Map<string, number>();
    for (const item of stems) counts.set(item.stem, (counts.get(item.stem) ?? 0) + 1);
    return [
      ...new Map(
        stems.map((item) => {
          const collide = counts.get(item.stem)! > 1;
          const preferView = collide && viewRow(item.name);
          const prefixKind = collide && (!preferView || item.kind === "datasource");
          const ident = this.ident(prefixKind ? `${item.kind}_${item.stem}` : item.stem);
          const kind = prefixKind ? item.kind : undefined;
          return [
            `${item.kind}/${item.stem}`,
            {
              stem: item.stem,
              ident,
              path: `${caseDirectories(this.paths.typesDir(item.kind), casing)}/${item.stem}.rs`,
              glob: kind === undefined ? {} : undefined,
              kind,
            },
          ];
        }),
      ).values(),
    ];
  }

}

const assignHelper = (type: string, nullable: boolean): string | undefined => {
  const helpers: Record<string, [string, string]> = {
    integer: ["assign_i32", "assign_i32_opt"],
    biginteger: ["assign_i64", "assign_i64_opt"],
    unsignedsmallinteger: ["assign_u16", "assign_u16_opt"],
    unsignedinteger: ["assign_u32", "assign_u32_opt"],
    unsignedbiginteger: ["assign_u64", "assign_u64_opt"],
    boolean: ["assign_bool", "assign_bool_opt"],
    string: ["assign_string", "assign_string_opt"],
    text: ["assign_string", "assign_string_opt"],
    datetime: ["assign_datetime", "assign_datetime_opt"],
    uuid: ["assign_uuid", "assign_uuid_opt"],
    binary: ["assign_binary", "assign_binary_opt"],
    decimal: ["assign_decimal", "assign_decimal_opt"],
    float: ["assign_f64", "assign_f64_opt"],
    double: ["assign_f64", "assign_f64_opt"],
  };
  const pair = helpers[type];
  return pair === undefined ? undefined : nullable ? pair[1] : pair[0];
};

export const rustRepositoryGenerators = new RustRepositoryGenerators();
