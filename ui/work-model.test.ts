import test from "node:test";
import assert from "node:assert/strict";
import { CLOSE_CHOICES, closeStage, indicatorVisible, isBusy, workIndicator, workLines } from "./work-model.ts";

test("running work is described in the owner's words, counted", () => {
  assert.deepEqual(workLines([{ kind: "live_check", count: 2 }, { kind: "ssh_discovery", count: 1 }, { kind: "request", count: 1 }]),
    ["Checking 2 servers over SSH", "Reading your SSH configuration", "Finishing something you asked for"]);
  assert.deepEqual(workLines([{ kind: "open_session", count: 0 }]), []);
});

test("the indicator is absent when idle and says what is running when busy", () => {
  assert.equal(workIndicator(null), null);
  assert.equal(workIndicator({ items: [], closing: "none" }), null);
  assert.equal(isBusy({ items: [{ kind: "plugin_job", count: 1 }], closing: "none" }), true);
  assert.deepEqual(workIndicator({ items: [{ kind: "plugin_job", count: 1 }], closing: "none" }), { text: "Working", detail: "InfraWerf is working: Running a plugin job." });
  assert.equal(workIndicator({ items: [{ kind: "live_check", count: 1 }], closing: "when_finished" })?.text, "Closing when done");
  assert.equal(workIndicator({ items: [{ kind: "live_check", count: 1 }], closing: "stopping" })?.text, "Stopping");
});

test("the close dialog offers keep open, close when finished, stop and close, and is plain about what is lost", () => {
  assert.deepEqual(CLOSE_CHOICES.map(c => c.mode), ["none", "when_finished", "stopping"]);
  assert.deepEqual(CLOSE_CHOICES.map(c => c.label), ["Keep InfraWerf open", "Close when finished", "Stop the work and close"]);
  assert.match(CLOSE_CHOICES[2]!.detail, /not saved/);
  assert.match(CLOSE_CHOICES[2]!.detail, /already done on a server stays done/);
  assert.equal(closeStage("none").title, "InfraWerf is still working");
  assert.equal(closeStage("when_finished").title, "Closing when finished");
  assert.equal(closeStage("stopping").title, "Stopping the work");
});

test("quick work does not flicker the indicator", () => {
  assert.equal(indicatorVisible(1000, null, 1500), false);
  assert.equal(indicatorVisible(1000, null, 1800), true);
  assert.equal(indicatorVisible(null, 2000, 2300), true);
  assert.equal(indicatorVisible(null, 2000, 2500), false);
  assert.equal(indicatorVisible(null, null, 9999), false);
});
