import { isDeepStrictEqual } from "node:util";
import { parse, stringify } from "yaml";
import type { IDeterministicReader } from "@deterministic-code/generators-common/deterministic-reader";

const isKeyed = (item: unknown): item is Record<string, unknown> =>
  item !== null && typeof item === "object" && !Array.isArray(item) && Object.keys(item).length === 1;

const dropKeyed = (list: unknown, names: Set<string>): unknown => {
  if (!Array.isArray(list)) return list;
  return list.filter((item) => !isKeyed(item) || !names.has(Object.keys(item)[0]!));
};

const dropRemoved = (removed: unknown, names: Set<string>): unknown =>
  Array.isArray(removed) ? removed.filter((item) => typeof item !== "string" || !names.has(item)) : removed;

const dropKeyedDelta = (delta: unknown, names: Set<string>): unknown => {
  if (delta === null || typeof delta !== "object" || Array.isArray(delta)) return delta;
  const rec = delta as Record<string, unknown>;
  return {
    ...rec,
    ...(rec.added !== undefined ? { added: dropKeyed(rec.added, names) } : {}),
    ...(rec.changed !== undefined ? { changed: dropKeyed(rec.changed, names) } : {}),
    ...(rec.removed !== undefined ? { removed: dropRemoved(rec.removed, names) } : {}),
  };
};

const dropCollection = (body: unknown, collection: "types" | "seeds", names: Set<string>): unknown => {
  if (body === null || typeof body !== "object" || Array.isArray(body)) return body;
  const rec = { ...(body as Record<string, unknown>) };
  if (rec.content !== null && typeof rec.content === "object" && !Array.isArray(rec.content)) {
    const content = { ...(rec.content as Record<string, unknown>) };
    if (Array.isArray(content[collection])) content[collection] = dropKeyed(content[collection], names);
    rec.content = content;
  }
  if (rec[collection] === undefined) return rec;
  rec[collection] = Array.isArray(rec[collection]) ? dropKeyed(rec[collection], names) : dropKeyedDelta(rec[collection], names);
  return rec;
};

const dropFromTypesDoc = (root: unknown, names: Set<string>): unknown => {
  if (root === null || typeof root !== "object" || Array.isArray(root)) return root;
  const rec = root as Record<string, unknown>;
  if (!Array.isArray(rec.types)) return root;
  return { ...rec, types: dropKeyed(rec.types, names) };
};

const dropFromSeedsDoc = (root: unknown, names: Set<string>): unknown => {
  if (root === null || typeof root !== "object" || Array.isArray(root)) return root;
  const rec = root as Record<string, unknown>;
  if (!Array.isArray(rec.seeds)) return root;
  return { ...rec, seeds: dropKeyed(rec.seeds, names) };
};

const dropFromDiff = (root: unknown, names: Set<string>): unknown => {
  if (root === null || typeof root !== "object" || Array.isArray(root)) return root;
  const rec = root as Record<string, unknown>;
  const out: Record<string, unknown> = {};
  for (const [path, body] of Object.entries(rec)) {
    const file = path.slice(path.lastIndexOf("/") + 1);
    if (file === "datasource_seeds.yaml" || file.endsWith("_datasource_seeds.yaml")) out[path] = dropCollection(body, "seeds", names);
    else if (
      file === "types.yaml" ||
      file === "datasource.yaml" ||
      /^datasource\.[a-z0-9]+\.yaml$/.test(file) ||
      file.endsWith("_datasource.yaml") ||
      (file.endsWith(".yaml") && file !== "services.yaml" && file !== "settings.yaml" && file !== "routes.yaml" && file !== "ignore.yaml")
    ) {
      out[path] = dropCollection(body, "types", names);
    } else out[path] = body;
  }
  return out;
};

const rewrite = (text: string, names: Set<string>, transform: (root: unknown) => unknown): string => {
  const root = parse(text);
  const next = transform(root);
  return isDeepStrictEqual(root, next) ? text : stringify(next);
};

const versionDiff = /^(?:versions\/[^/]+\/)?version-\d{8}T\d{6}Z-\d{3}\/diff\.yaml$/;

const rewriteFile = (name: string, text: string, names: Set<string>, datasource: boolean): string => {
  if (datasource && versionDiff.test(name)) return rewrite(text, names, (root) => dropFromDiff(root, names));
  const file = name.slice(name.lastIndexOf("/") + 1);
  if (file === "datasource_seeds.yaml" || file === "datasource_seeds.yaml.authored")
    return datasource ? rewrite(text, names, (root) => dropFromSeedsDoc(root, names)) : text;
  if (!file.endsWith(".yaml") && !file.endsWith(".yaml.authored")) return text;
  if (file.startsWith("datasource.") || file === "datasource.yaml" || file === "datasource.yaml.authored") {
    return datasource ? rewrite(text, names, (root) => dropFromTypesDoc(root, names)) : text;
  }
  if (file === "services.yaml" || file === "routes.yaml" || file === "settings.yaml" || file === "ignore.yaml") return text;
  return rewrite(text, names, (root) => dropFromTypesDoc(root, names));
};

export const withoutIgnored = (
  reader: IDeterministicReader,
  names: Set<string>,
  kind: "types" | "datasource",
): IDeterministicReader => {
  if (names.size === 0) return reader;
  const cache = new Map<string, string>();
  return {
    exists: (name) => reader.exists(name),
    read: async (name) => {
      const hit = cache.get(name);
      if (hit !== undefined) return hit;
      const text = rewriteFile(name, await reader.read(name), names, kind === "datasource");
      cache.set(name, text);
      return text;
    },
  };
};
