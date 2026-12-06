import test from "node:test";
import assert from "node:assert/strict";
import { scheduleLabel, sourceStatus, STORE_SCHEDULES } from "./plugin-store-model.ts";
import type { CatalogSourceView } from "./contracts.gen.ts";

const source = (over: Partial<CatalogSourceView>): CatalogSourceView => ({ id: "c", url: "https://example.org/index.json", key_id: "ABCD", builtin: false, added_at: "2026-12-06T00:00:00Z", fetched_at: null, problem: null, name: null, plugins: [], ...over });
const when = (at: string) => at.slice(0, 10);

test("schedules are the three the core accepts, in words", () => {
  assert.deepEqual([...STORE_SCHEDULES], [6, 24, 168]);
  assert.deepEqual(STORE_SCHEDULES.map(scheduleLabel), ["Every 6 hours", "Every day", "Every week"]);
});

test("a catalog's status says whether it was fetched, refused or never fetched", () => {
  assert.match(sourceStatus(source({}), when), /Not fetched yet/);
  assert.equal(sourceStatus(source({ fetched_at: "2026-12-06T10:00:00Z" }), when), "Fetched and checked 2026-12-06: 0 plugins.");
  const refused = sourceStatus(source({ fetched_at: "2026-12-05T10:00:00Z", problem: { code: "signature_invalid", message: "The signature does not match." } }), when);
  assert.match(refused, /refused: The signature does not match\./);
  assert.match(refused, /Still showing what it listed on 2026-12-05/);
});
