/** Helpers shared by stored-procedure generation. */

export interface ProcField {
  name: string;
  type: string;
  size?: number;
  includeInCreate?: boolean;
  includeInUpdate?: boolean;
}

export interface ProcTable {
  fields: ProcField[];
  pkName?: string;
}

/** The entity's primary key field. */
export const pkFieldOf = (table: ProcTable): ProcField => {
  const field = table.fields.find((f) => f.name === table.pkName);
  if (field === undefined) throw new Error("missing primary key");
  return field;
};

export const createParamFields = (table: ProcTable): ProcField[] =>
  table.fields.filter((f) => f.includeInCreate !== false);

export const updateParamFields = (table: ProcTable): ProcField[] =>
  table.fields.filter((f) => f.includeInUpdate === true);
