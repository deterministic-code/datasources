import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import {
  CACHE_MESSAGE,
  cacheLookupViolations,
  childRepoViolations,
  MESSAGE,
  repoFiles,
  scanCacheLookup,
  scanPaths,
} from "./generated-child-repos.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

test("child fields typed as CRUDRepository are violations", () => {
  assert.equal(childRepoViolations('    pub address: Arc<CRUDRepository<Address>>,').length, 1);
  assert.equal(childRepoViolations("  readonly address: CRUDRepository<Address>;").length, 1);
  assert.equal(childRepoViolations("    public ICRUDRepository<Address> Address { get; }").length, 1);
  assert.equal(childRepoViolations("    pub {{field}}: Arc<CRUDRepository<{{typeName}}>>,").length, 1);
});

test("inner Deref and class inheritance are allowed", () => {
  assert.equal(childRepoViolations("    pub(crate) inner: Arc<CRUDRepository<Contact>>,").length, 0);
  assert.equal(childRepoViolations("    type Target = CRUDRepository<Contact>;").length, 0);
  assert.equal(childRepoViolations("public sealed class ContactsRepository : CRUDRepository<Contact>").length, 0);
  assert.equal(childRepoViolations("export class ContactsRepository extends CRUDRepository<Contact> {").length, 0);
  assert.equal(childRepoViolations("    pub address: AddressesRepository,").length, 0);
});

test("templates and sample generated repositories use generated child types", () => {
  const hits = scanPaths(repoFiles(root));
  assert.deepEqual(hits, [], MESSAGE);
});

test("cache_lookup violations match the old emit", () => {
  assert.equal(cacheLookupViolations("datasources::forward_repository!(cache AddressTypesRepository, AddressType);").length, 1);
  assert.equal(cacheLookupViolations("    fn cached() -> Vec<AddressType> {").length, 1);
  assert.equal(cacheLookupViolations('datasources::forward_repository!(readonly AddressTypesRepository, AddressType, "AddressType");').length, 0);
  assert.equal(cacheLookupViolations("datasources::bind_generated!(readonly AddressTypesRepository, AddressType, \"AddressType\");").length, 0);
});

test("committed rust sample repositories do not use the cache macro", () => {
  const hits = scanCacheLookup(repoFiles(root));
  assert.deepEqual(hits, [], CACHE_MESSAGE);
});
