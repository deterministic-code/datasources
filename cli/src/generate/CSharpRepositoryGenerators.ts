import { generate as datasource } from "@deterministic-code/csharp-generators/generate-datasource-types";
import { generate as views } from "@deterministic-code/csharp-generators/generate-view-types";
import { defaultValueConverter } from "@deterministic-code/csharp-generators/deterministic-type-converter";
import { createCasingStrategy, type ICasingStrategy } from "@deterministic-code/generators-common/casing-strategy";
import type { IDeterministic } from "@deterministic-code/deterministic-generators-common/parser";
import { fill } from "@deterministic-code/generators-common/fill";
import { content, type GenerateEntry } from "@deterministic-code/generators-common/generate-entry";
import { convertCacheExpr, type CacheCell } from "./cacheLookup.ts";
import type { RepositoryModel } from "./RepositoryModel.ts";
import { RepositoryGenerator } from "./RepositoryGenerator.ts";
import { registryTmpl, repositoryTmpl, schemaTmpl } from "./templates/csharp.ts";

class CSharpRepositoryGenerators extends RepositoryGenerator {
  readonly types = { datasource, views };

  typesPrefix = (): string => "";

  generateSchema(models: RepositoryModel[], settings: Record<string, string>, _spec: IDeterministic): GenerateEntry[] {
    const casing = createCasingStrategy("csharp", settings);
    return models.map((model) =>
      content(`${this.schemaFile(model.specName, casing)}.cs`, fill(schemaTmpl, this.schemaOf(model, casing))),
    );
  }

  generate(models: RepositoryModel[], settings: Record<string, string>, _spec: IDeterministic): GenerateEntry[] {
    const casing = createCasingStrategy("csharp", settings);
    return [
      ...models.map((model) => content(`${this.repositoryFile(model.specName, casing)}.cs`, fill(repositoryTmpl, this.repository(model, casing, settings)))),
      content(
        `${casing.convertFileName("repository_registry")}.cs`,
        fill(registryTmpl, {
          registryClass: casing.convertTypes("repository_registry"),
          models: models.map((model) => ({
            plural: this.quote(this.bindName(model.specName, casing, "types")),
            typeName: model.typeName,
            className: this.repositoryClass(model.specName, casing),
          })),
        }),
      ),
    ];
  }

  protected cacheExpr(cell: CacheCell, _settings: Record<string, string>): string {
    return convertCacheExpr(defaultValueConverter, cell.type, cell.value, "null");
  }

  private repository(model: RepositoryModel, casing: ICasingStrategy, settings: Record<string, string>): Record<string, unknown> {
    const children = this.childrenOf(model, casing);
    const enrichments = model.enrichments.map((item) => this.enrichmentOf(item, casing, model.specName));
    const dialects = this.dialectsBag(model);
    return {
      typeName: model.typeName,
      entity: `${model.typeHome === "view" ? "Backend.Types.View" : "Backend.Types.Datasource"}.${model.typeName}`,
      className: this.repositoryClass(model.specName, casing),
      cache: this.cacheBag(model, casing, settings),
      view: model.typeHome === "view" ? {} : undefined,
      readonly: model.readonly ? {} : undefined,
      children,
      enrichments,
      setup: children.length === 0 && enrichments.length === 0 ? undefined : {},
      hasTree: model.enrichments.some((item) => item.kind === "tree") ? {} : undefined,
      hasGraph: model.enrichments.some((item) => item.kind === "graph" || item.kind === "linked") ? {} : undefined,
      ...this.writeOf(model, casing),
      builder: dialects.length === 0 ? undefined : { dialects },
      schema: this.schemaBag(model.schema),
      ...this.schemaOf(model, casing),
      ...this.optionsOf(model),
    };
  }
}

export const csharpRepositoryGenerators = new CSharpRepositoryGenerators();
