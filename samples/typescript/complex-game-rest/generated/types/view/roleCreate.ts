// schema-version: 1.0
/** View RoleCreate. */
export const roleCreate = (init: Partial<RoleCreate>): RoleCreate => Object.assign(new RoleCreate(), init);
export class RoleCreate {
  name: string = "";
  description: string = "";
  isEnabled: boolean = true;
}
