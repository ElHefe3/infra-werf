import test from "node:test";
import assert from "node:assert/strict";
import { changeBlock, entryMark, groupEntries, loosenedNote, profileTitle, valueJson } from "./safety-model.ts";

const entry = (over: object) => ({ setting: "s", group: "G", protects: "p", default: "5", profile_value: "5", current: "5", loosened: false, changed_from_profile: false, ...over });

test("a setting is marked only when it differs", () => {
  assert.equal(entryMark(entry({})), "");
  assert.equal(entryMark(entry({ loosened: true })), "Loosened by profile");
  assert.equal(entryMark(entry({ loosened: true, changed_from_profile: true })), "Changed from profile");
});

test("settings are grouped in the core's order", () => {
  const groups = groupEntries([entry({ setting: "a", group: "One" }), entry({ setting: "b", group: "Two" }), entry({ setting: "c", group: "One" })] as never);
  assert.deepEqual(groups.map(g => [g.group, g.entries.map(e => e.setting)]), [["One", ["a", "c"]], ["Two", ["b"]]]);
});

test("changes need a PIN and say so", () => {
  assert.match(changeBlock({ set: false }), /Set a PIN first/);
  assert.equal(changeBlock({ set: true }), "");
  assert.equal(changeBlock(null), "");
});

test("an edited value is turned into JSON that fits the setting", () => {
  assert.equal(valueJson({ default: "5" }, "12"), "12");
  assert.equal(valueJson({ default: "5" }, "-1"), null);
  assert.equal(valueJson({ default: "5" }, "soon"), null);
  assert.equal(valueJson({ default: "false" }, "true"), "true");
  assert.equal(valueJson({ default: "false" }, "yes"), null);
  assert.equal(valueJson({ default: "(none)" }, "*?"), "\"*?\"");
  assert.equal(valueJson({ default: "[]" }, "[\"https://a.example\"]"), "[\"https://a.example\"]");
  assert.equal(valueJson({ default: "[]" }, "[oops"), null);
});

test("names and notes read plainly", () => {
  assert.equal(profileTitle("balanced"), "Balanced");
  assert.equal(loosenedNote(0), "");
  assert.equal(loosenedNote(1), "1 safety setting is loosened.");
  assert.equal(loosenedNote(4), "4 safety settings are loosened.");
});
