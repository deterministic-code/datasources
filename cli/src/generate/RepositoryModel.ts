import type { ICasingStrategy } from "@deterministic-code/generators-common/casing-strategy";
import type { CacheCell } from "./cacheLookup.ts";

export type SchemaColumn = {
  from: string;
  type: string;
  nullable: boolean;
  hasDefault: boolean;
  isId: boolean;
};

export type Pair = { from: string; to: string };

export type PlannedEnrichment = {
  destination: string;
  source: string;
  relatedKey: string;
  relatedProperty?: string;
  dictionaryKey?: string;
  kind: "list" | "object" | "linked" | "dictionary" | "tree" | "graph";
  via: string;
  viaType: string;
  payloadType?: string;
  link?: string;
  linkType?: string;
  parentFk?: string;
  relatedFk?: string;
  keys?: { source: string; relatedKey: string }[];
};

export type RepositoryModel = {
  specName: string;
  typeName: string;
  typeHome: "view" | "datasource";
  table: string;
  propertyMappings: Pair[];
  ids: string[];
  readProperties: string[];
  createProperties: string[];
  updateProperties: string[];
  schema: SchemaColumn[];
  optionsByProvider?: Record<string, RepositoryOptionsModel>;
  enrichments: PlannedEnrichment[];
  readonly: boolean;
  cacheRows?: CacheCell[][];
};

export type RepositoryOptionsModel = Pick<
  RepositoryModel,
  "table" | "ids" | "readProperties" | "createProperties" | "updateProperties" | "propertyMappings"
>;

const same = (left: string[], right: string[]): boolean =>
  left.length === right.length && left.every((name, index) => name === right[index]);

const samePairs = (left: Pair[], right: Pair[]): boolean =>
  left.length === right.length && left.every((pair, index) => pair.from === right[index]?.from && pair.to === right[index]?.to);

const sameOptions = (left: RepositoryOptionsModel, right: RepositoryOptionsModel): boolean =>
  left.table === right.table &&
  same(left.ids, right.ids) &&
  same(left.readProperties, right.readProperties) &&
  same(left.createProperties, right.createProperties) &&
  same(left.updateProperties, right.updateProperties) &&
  samePairs(left.propertyMappings, right.propertyMappings);

export const dialectsOf = (model: RepositoryModel): Array<[string, RepositoryOptionsModel]> =>
  Object.entries(model.optionsByProvider ?? {}).filter(([, planned]) => !sameOptions(model, planned));

export const childField = (casing: ICasingStrategy, specName: string): string => casing.convertFields(specName);

export type LinkedEnrichment = PlannedEnrichment & {
  link: string;
  linkType: string;
  parentFk: string;
  relatedFk: string;
};

export const isLinked = (item: PlannedEnrichment): item is LinkedEnrichment => item.kind === "linked";

export type GraphEnrichment = PlannedEnrichment & {
  kind: "graph";
  link: string;
  linkType: string;
  parentFk: string;
  relatedFk: string;
};

export const isGraph = (item: PlannedEnrichment): item is GraphEnrichment => item.kind === "graph";

export const isSelfVia = (item: PlannedEnrichment, specName?: string): boolean =>
  item.kind === "tree" || item.kind === "graph" || (item.kind === "object" && specName !== undefined && item.via === specName);

export const children = (model: RepositoryModel): Array<{ specName: string; typeName: string }> => {
  const rows = new Map<string, string>();
  for (const item of model.enrichments) {
    if (!isSelfVia(item, model.specName)) rows.set(item.via, item.viaType);
    if (isLinked(item) || isGraph(item)) rows.set(item.link, item.linkType);
  }
  return [...rows].map(([specName, typeName]) => ({ specName, typeName }));
};
