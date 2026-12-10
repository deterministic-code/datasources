export const join = (...parts) =>
  parts
    .filter((part) => part !== "")
    .join("/")
    .replace(/\/{2,}/g, "/");

export const dirname = (path) => {
  const trimmed = path.replace(/\/+$/, "");
  const index = trimmed.lastIndexOf("/");
  if (index <= 0) return "/";
  return trimmed.slice(0, index);
};

export const basename = (path) => path.replace(/\/+$/, "").split("/").pop() ?? "";

export const isAbsolute = (path) => path.startsWith("/");

export const relative = (from, to) => {
  const fromParts = from.split("/").filter(Boolean);
  const toParts = to.split("/").filter(Boolean);
  let i = 0;
  while (i < fromParts.length && i < toParts.length && fromParts[i] === toParts[i]) i++;
  return [...fromParts.slice(i).map(() => ".."), ...toParts.slice(i)].join("/") || ".";
};

export const resolve = (...parts) => join("/", ...parts);

export const sep = "/";

export const posix = {
  join,
  dirname,
  basename,
  isAbsolute,
  relative,
  resolve,
  sep,
};
