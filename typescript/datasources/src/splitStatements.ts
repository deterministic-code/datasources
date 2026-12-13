const defaultSeparator = "GO";

export const splitStatements = (sql: string, separator = defaultSeparator): string[] => {
  const parts: string[] = [];
  const lines: string[] = [];
  for (const line of sql.replace(/\r\n/g, "\n").replace(/\r/g, "\n").split("\n")) {
    if (line.trim().toUpperCase() === separator.toUpperCase()) {
      const part = lines.join("\n").trim();
      if (part) parts.push(part);
      lines.length = 0;
      continue;
    }
    lines.push(line);
  }
  const tail = lines.join("\n").trim();
  if (tail) parts.push(tail);
  return parts;
};
