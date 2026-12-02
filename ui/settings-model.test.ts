import test from "node:test";
import assert from "node:assert/strict";
import { canChange, canReset, showValue, sourceLabel } from "./settings-model.ts";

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
