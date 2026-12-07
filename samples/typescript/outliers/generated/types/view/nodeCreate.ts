// schema-version: 1.0
/** View NodeCreate. */
export const nodeCreate = (init: Partial<NodeCreate>): NodeCreate => Object.assign(new NodeCreate(), init);
export class NodeCreate {
  value: string = "";
}
