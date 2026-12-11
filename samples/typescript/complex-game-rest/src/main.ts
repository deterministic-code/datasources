import "../generated/repositories/repositoryRegistry.ts";
import "./datasources-register.ts";
import { Datasource, Operator, Where } from "@deterministic-code/datasources";
import { AddressesRepository } from "../generated/repositories/addressesRepository.ts";
import { AddressTypesRepository } from "../generated/repositories/addressTypesRepository.ts";
import { CategoriesRepository } from "../generated/repositories/categoriesRepository.ts";
import { ContactPreferencesRepository } from "../generated/repositories/contactPreferencesRepository.ts";
import { ContactSettingsRepository } from "../generated/repositories/contactSettingsRepository.ts";
import { ContactSourcesRepository } from "../generated/repositories/contactSourcesRepository.ts";
import { ContactsRepository } from "../generated/repositories/contactsRepository.ts";
import { GameSettingsRepository } from "../generated/repositories/gameSettingsRepository.ts";
import { GameStatesRepository } from "../generated/repositories/gameStatesRepository.ts";
import { GamesRepository } from "../generated/repositories/gamesRepository.ts";
import { GroupsRepository } from "../generated/repositories/groupsRepository.ts";
import { ItemGraphsRepository } from "../generated/repositories/itemGraphsRepository.ts";
import { ItemLinksRepository } from "../generated/repositories/itemLinksRepository.ts";
import { ItemsRepository } from "../generated/repositories/itemsRepository.ts";
import { PhonesRepository } from "../generated/repositories/phonesRepository.ts";
import { ReviewsRepository } from "../generated/repositories/reviewsRepository.ts";
import { RolesRepository } from "../generated/repositories/rolesRepository.ts";
import { SkillsRepository } from "../generated/repositories/skillsRepository.ts";
import { SkillTreesRepository } from "../generated/repositories/skillTreesRepository.ts";
import { UserGroupsRepository } from "../generated/repositories/userGroupsRepository.ts";
import { UserRolesRepository } from "../generated/repositories/userRolesRepository.ts";
import { UserSettingsRepository } from "../generated/repositories/userSettingsRepository.ts";
import { UsersRepository } from "../generated/repositories/usersRepository.ts";
import type { Group } from "../generated/types/datasource/group.ts";
import type { Role } from "../generated/types/datasource/role.ts";
import { Api } from "./api.ts";
import { toJson } from "./jsonObject.ts";

await using ds = Datasource.default;
const connection = await ds.createConnection();
await connection.open();
const api = new Api(
  new UsersRepository(connection),
  new CategoriesRepository(connection),
  new GamesRepository(connection),
  new ReviewsRepository(connection),
  new GameStatesRepository(connection),
  new ContactsRepository(connection),
  new SkillsRepository(connection),
  new SkillTreesRepository(connection),
  new ItemsRepository(connection),
  new ItemLinksRepository(connection),
  new ItemGraphsRepository(connection),
);
const roles = new RolesRepository(connection);
const groups = new GroupsRepository(connection);
const sources = new ContactSourcesRepository(connection);
const role = await roles.create({ name: "player", description: "plays" } as Role);
const group = await groups.create({ name: "guild", description: "guild" } as Group);
const source = await sources.readSingle(new Where(new Operator.Equals("name", "Manual")));
if (source == null) throw new Error("source");
{
  const addressTypes = new AddressTypesRepository(connection);
  const names: string[] = [];
  for await (const row of addressTypes.read()) names.push(row.name);
  names.sort();
  if (names.join() !== "Home,Work") throw new Error("address types cache");
  const home = await addressTypes.readSingle(new Where(new Operator.Equals("name", "Home")));
  if (home?.name !== "Home") throw new Error("address types where");
}

const user = await call(api, "POST", "/users", {
  username: "ada",
  password: "secret",
  settings: { theme: "dark" },
  roles: [{ name: role.name, description: role.description }],
  groups: [{ name: group.name, description: group.description }],
}, 201);
const userId = user.id;
const listed = await call(api, "GET", "/users?username=ada", undefined, 200);
if (!Array.isArray(listed) || listed.length !== 1) throw new Error("get users username");
{
  const usersRepo = new UsersRepository(connection);
  const settingsRepo = new UserSettingsRepository(connection);
  const rolesRepo = new UserRolesRepository(connection);
  const groupsRepo = new UserGroupsRepository(connection);
  const byUser = new Where(new Operator.Equals("userId", userId));
  const settingIds = keys(await collect(settingsRepo.read(byUser)), (row) => [row.id, row.uuid]);
  const roleIds = keys(await collect(rolesRepo.read(byUser)), (row) => [row.id, row.uuid]);
  const groupIds = keys(await collect(groupsRepo.read(byUser)), (row) => [row.id, row.uuid]);
  const userRow = await usersRepo.readSingleById(userId);
  if (userRow == null) throw new Error("user row");
  userRow.username = "ada-keep";
  await usersRepo.update(userRow);
  same("user_settings", settingIds, await collect(settingsRepo.read(byUser)), (row) => [row.id, row.uuid]);
  same("user_roles", roleIds, await collect(rolesRepo.read(byUser)), (row) => [row.id, row.uuid]);
  same("user_groups", groupIds, await collect(groupsRepo.read(byUser)), (row) => [row.id, row.uuid]);
}
await call(api, "PUT", `/users?id=${userId}`, {
  username: "ada-byron",
  password: "secret",
  settings: { theme: "sepia" },
  roles: [{ name: role.name }],
  groups: [{ name: group.name }],
}, 200);
const loaded = await call(api, "GET", `/users?id=${userId}`, undefined, 200);
if (!Array.isArray(loaded) || loaded[0].username !== "ada-byron") throw new Error("put users");

const root = await call(api, "POST", "/categories", { name: "arcade", description: "root" }, 201);
const rootId = root.id;
const child = await call(api, "POST", "/categories", { name: "shooter", description: "child", parent: { id: rootId } }, 201);
const childId = child.id;
if (child.parent?.id !== rootId) throw new Error("create nested parent");
const roots = await call(api, "GET", "/categories?category_id=", undefined, 200);
if (!Array.isArray(roots) || roots.length !== 1 || roots[0].id !== rootId) throw new Error("get category roots");
const children = await call(api, "GET", `/categories?categoryId=${rootId}`, undefined, 200);
if (!Array.isArray(children) || children.length !== 1 || children[0].id !== childId) throw new Error("get category children");
if (children[0].parent?.id !== rootId || children[0].parent?.name !== "arcade") throw new Error("read nested parent");
{
  const categoriesRepo = new CategoriesRepository(connection);
  const category = await categoriesRepo.readSingleById(childId);
  if (category == null) throw new Error("category row");
  category.description = "kept";
  await categoriesRepo.update(category);
  const loaded = await categoriesRepo.readSingleById(childId);
  if (loaded?.parent?.id !== rootId) throw new Error("category parent id");
}

const game = await call(api, "POST", "/games", {
  name: "star",
  description: "space",
  location: "orbit",
  settings: { lives: "3" },
  categories: [{ id: childId, name: "shooter" }],
}, 201);
const gameId = game.id;
await call(api, "GET", `/games?id=${gameId}`, undefined, 200);
{
  const gamesRepo = new GamesRepository(connection);
  const settingsRepo = new GameSettingsRepository(connection);
  const byGame = new Where(new Operator.Equals("gameId", gameId));
  const settingIds = keys(await collect(settingsRepo.read(byGame)), (row) => [row.id, row.uuid]);
  const gameRow = await gamesRepo.readSingleById(gameId);
  if (gameRow == null) throw new Error("game row");
  gameRow.location = "dock";
  await gamesRepo.update(gameRow);
  same("game_settings", settingIds, await collect(settingsRepo.read(byGame)), (row) => [row.id, row.uuid]);
}
await call(api, "PUT", `/games?id=${gameId}`, {
  name: "star-2",
  description: "space",
  location: "orbit",
  settings: { lives: "5" },
  categories: [{ id: childId, name: "shooter" }],
}, 200);

const review = await call(api, "POST", "/reviews", { gameId, userId, description: "fun", rating: "4.50", isApproved: true }, 201);
const reviewId = review.id;
await call(api, "GET", `/reviews?gameId=${gameId}&userId=${userId}`, undefined, 200);
await call(api, "PUT", `/reviews?id=${reviewId}`, { gameId, userId, description: "great", rating: "5.00", isApproved: true }, 200);

const state = await call(api, "POST", "/game_states", { gameId, userId, state: "intro" }, 201);
const stateId = state.id;
await call(api, "GET", `/game_states?gameId=${gameId}&userId=${userId}`, undefined, 200);
await call(api, "PUT", `/game_states?id=${stateId}`, { gameId, userId, state: "boss" }, 200);

const contact = await call(api, "POST", "/contacts", {
  firstName: "Ada",
  lastName: "Lovelace",
  contactSourceName: source.name,
  userId,
  addresses: [
    { addressTypeName: "Home", line1: "12 Analytical Engine", city: "London", country: "GB" },
    { addressTypeName: "Work", line1: "1 Strand", city: "London", country: "GB" },
  ],
  phones: [{ phoneTypeName: "Mobile", number: "555-0100" }],
}, 201);
const contactId = contact.id;
const created = await call(api, "GET", `/contacts?id=${contactId}`, undefined, 200);
requireAdaChildren(created, "Home", "London", "555-0100");
{
  const contactsRepo = new ContactsRepository(connection);
  const addressesRepo = new AddressesRepository(connection);
  const phonesRepo = new PhonesRepository(connection);
  const settingsRepo = new ContactSettingsRepository(connection);
  const prefsRepo = new ContactPreferencesRepository(connection);
  const byContact = new Where(new Operator.Equals("contactId", contactId));
  const addressIds = keys(await collect(addressesRepo.read(byContact)), (row) => [row.id, row.uuid]);
  const phoneIds = keys(await collect(phonesRepo.read(byContact)), (row) => [row.id, row.uuid]);
  const settingIds = keys(await collect(settingsRepo.read(byContact)), (row) => [row.id, row.uuid]);
  const prefIds = keys(await collect(prefsRepo.read(byContact)), (row) => [row.id, row.uuid]);
  const loadedContact = await contactsRepo.readSingleById(contactId);
  if (loadedContact == null) throw new Error("contact row");
  loadedContact.notes = "kept";
  await contactsRepo.update(loadedContact);
  same("addresses", addressIds, await collect(addressesRepo.read(byContact)), (row) => [row.id, row.uuid]);
  same("phones", phoneIds, await collect(phonesRepo.read(byContact)), (row) => [row.id, row.uuid]);
  same("contact_settings", settingIds, await collect(settingsRepo.read(byContact)), (row) => [row.id, row.uuid]);
  same("contact_preferences", prefIds, await collect(prefsRepo.read(byContact)), (row) => [row.id, row.uuid]);
}
if (contactRow(created).contactSourceName !== source.name) throw new Error("contact source name");
if (addressByLine1(contactRow(created), "1 Strand").addressTypeName !== "Work")
  throw new Error("create work address");
const engine = addressByLine1(contactRow(created), "12 Analytical Engine");
const phone = contactRow(created).phones[0];
await call(api, "PUT", `/contacts?id=${contactId}`, {
  firstName: "Ada Byron",
  lastName: "Lovelace",
  contactSourceName: source.name,
  userId,
  addresses: [
    {
      id: engine.id,
      addressTypeName: "Work",
      line1: "12 Analytical Engine",
      city: "Cambridge",
      country: "FR",
    },
    { addressTypeName: "Home", line1: "1 College", city: "Cambridge", country: "GB" },
  ],
  phones: [{ id: phone.id, phoneTypeName: "Mobile", number: "555-0111" }],
}, 200);
const updated = await call(api, "GET", `/contacts?id=${contactId}`, undefined, 200);
requireAdaChildren(updated, "Work", "Cambridge", "555-0111");
if (addressByLine1(contactRow(updated), "1 College").addressTypeName !== "Home")
  throw new Error("update home address");

const combat = await call(api, "POST", "/skills", { name: "combat", parentSkillId: null }, 201);
const combatId = combat.id;
const melee = await call(api, "POST", "/skills", { name: "melee", parentSkillId: combatId }, 201);
const meleeId = melee.id;
const swordSkill = await call(api, "POST", "/skills", { name: "sword", parentSkillId: meleeId }, 201);
const nest = await call(api, "GET", `/skill_tree?id=${combatId}`, undefined, 200);
if (!Array.isArray(nest) || nest.length !== 1 || nest[0].children[0].name !== "melee" || nest[0].children[0].children[0].name !== "sword")
  throw new Error("skill nest");
if (nest[0].children[0].children[0].children.length !== 0) throw new Error("skill nest leaf");

const loopA = await call(api, "POST", "/skills", { name: "loop-a", parentSkillId: null }, 201);
const loopB = await call(api, "POST", "/skills", { name: "loop-b", parentSkillId: loopA.id }, 201);
const loopC = await call(api, "POST", "/skills", { name: "loop-c", parentSkillId: loopB.id }, 201);
await call(api, "PUT", `/skills?id=${loopA.id}`, { name: "loop-a", parentSkillId: loopC.id }, 200);
const cycle = await call(api, "GET", `/skill_tree?id=${loopA.id}`, undefined, 200);
if (!Array.isArray(cycle) || cycle[0].children[0].name !== "loop-b" || cycle[0].children[0].children[0].name !== "loop-c")
  throw new Error("skill cycle");
if (cycle[0].children[0].children[0].children.length !== 0) throw new Error("skill cycle cut");

const sword = await call(api, "POST", "/items", { name: "sword" }, 201);
const shield = await call(api, "POST", "/items", { name: "shield" }, 201);
const potion = await call(api, "POST", "/items", { name: "potion" }, 201);
await call(api, "POST", "/item_links", { fromItemId: sword.id, toItemId: shield.id }, 201);
await call(api, "POST", "/item_links", { fromItemId: sword.id, toItemId: potion.id }, 201);
const graph = await call(api, "GET", `/item_graph?id=${sword.id}`, undefined, 200);
const edgeNames = [...graph[0].edges.map((edge: { name: string }) => edge.name)].sort().join(",");
if (!Array.isArray(graph) || edgeNames !== "potion,shield") throw new Error("item graph");

for (const target of [
  `/contacts?id=${contactId}`,
  `/reviews?id=${reviewId}`,
  `/game_states?id=${stateId}`,
  `/games?id=${gameId}`,
  `/categories?id=${childId}`,
  `/categories?id=${rootId}`,
  `/users?id=${userId}`,
]) {
  await call(api, "DELETE", target, undefined, 204);
  await call(api, "DELETE", target, undefined, 404);
  await call(api, "PUT", target, {}, 404);
}

async function collect<T>(rows: AsyncIterable<T>): Promise<T[]> {
  const collected: T[] = [];
  for await (const row of rows) collected.push(row);
  return collected;
}

function keys<T>(rows: T[], key: (row: T) => [number, string]): [number, string][] {
  return rows.map(key).sort((left, right) => left[0] - right[0]);
}

function same<T>(name: string, before: [number, string][], rows: T[], key: (row: T) => [number, string]) {
  const after = keys(rows, key);
  if (JSON.stringify(before) !== JSON.stringify(after)) throw new Error(`${name} ids`);
}

async function call(api: Api, method: string, target: string, body: object | undefined, status: number) {
  const result = await api.handle(method, target, body == null ? undefined : toJson(body));
  if (result.status !== status) throw new Error(`${method} ${target} => ${result.status} ${result.body}`);
  return result.body.length === 0 ? {} : JSON.parse(result.body);
}

function contactRow(listed: any) {
  if (!Array.isArray(listed) || listed.length !== 1) throw new Error("contact list");
  return listed[0];
}

function addressByLine1(contact: any, line1: string) {
  const address = contact.addresses.find((row) => row.line1 === line1);
  if (address == null) throw new Error(line1);
  return address;
}

function requireAdaChildren(listed: any, engineType: string, engineCity: string, number: string) {
  const contact = contactRow(listed);
  if (contact.addresses.length !== 2 || contact.phones.length !== 1) throw new Error("child counts");
  const engine = addressByLine1(contact, "12 Analytical Engine");
  if (engine.addressTypeName !== engineType || engine.city !== engineCity) throw new Error("engine address");
  if (engine.contactId !== contact.id) throw new Error("address contactId");
  const phone = contact.phones[0];
  if (phone.number !== number || phone.phoneTypeName !== "Mobile") throw new Error("phone");
  if (phone.contactId !== contact.id) throw new Error("phone contactId");
}
