import test from "node:test";
import assert from "node:assert/strict";
import { syncBadge, syncLabel, canChange, canReset, showValue, sourceLabel } from "./settings-model.ts";

test("each layer has its own label and a lock is stated", () => {
  assert.equal(sourceLabel({ layer: "default", locked: false }), "Built-in default");
  assert.equal(sourceLabel({ layer: "workspace", locked: false }), "Set by the workspace");
  assert.equal(sourceLabel({ layer: "person", locked: false }), "Your own choice");
  assert.equal(sourceLabel({ layer: "workspace", locked: true }), "Set by the workspace (locked)");
});

test("a locked setting cannot be changed and only a personal value can be reset", () => {
  assert.ok(canChange({ locked: false }) && !canChange({ locked: true }));
  assert.ok(canReset({ layer: "person" }) && !canReset({ layer: "workspace" }) && !canReset({ layer: "default" }));
});

test("values read plainly", () => {
  assert.deepEqual([showValue(true), showValue(false), showValue(50), showValue("x")], ["On", "Off", "50", "x"]);
});

test("the sharing state is stated plainly with the waiting count", () => {
  assert.equal(syncLabel({ state: "local_only", queued: 0, server: null }), "Local only: no server is set up.");
  assert.equal(syncLabel({ state: "not_yet_shared", queued: 1, server: null }), "Not yet shared: 1 change waiting for a server.");
  assert.equal(syncLabel({ state: "offline", queued: 3, server: "lab" }), "Offline: lab cannot be reached; 3 changes waiting.");
  assert.match(syncLabel({ state: "out_of_sync", queued: 0, server: "lab" }), /^Out of sync/);
  assert.equal(syncLabel({ state: "shared", queued: 0, server: "lab" }), "Shared with lab.");
});

test("the map shows nothing for a local-only workspace and a mark for every other state", () => {
  assert.equal(syncBadge({ state: "local_only", queued: 0 }), null);
  assert.deepEqual(syncBadge({ state: "shared", queued: 0 }), { text: "Shared", tone: "ok" });
  assert.deepEqual(syncBadge({ state: "not_yet_shared", queued: 2 }), { text: "Not yet shared (2)", tone: "wait" });
  assert.deepEqual(syncBadge({ state: "offline", queued: 1 }), { text: "Server offline (1)", tone: "warn" });
  assert.deepEqual(syncBadge({ state: "out_of_sync", queued: 0 }), { text: "Out of sync", tone: "warn" });
});
