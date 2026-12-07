// schema-version: 1.0
/** View UserBaseCreate. */
export const userBaseCreate = (init: Partial<UserBaseCreate>): UserBaseCreate => Object.assign(new UserBaseCreate(), init);
export class UserBaseCreate {
  username: string = "";
  password: string = "";
  isEnabled: boolean = true;
}
