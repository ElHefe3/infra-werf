// How a setting's source is shown (T073). Kept apart from any component so a
// unit test can pin the wording.
import type { SettingLayer, SettingReading, SettingValue } from "./contracts.gen.ts";

/** Where a value comes from, in the words the interface shows. */
export function sourceLabel(reading: Pick<SettingReading, "layer" | "locked">): string {
  const base: Record<SettingLayer, string> = {
    default: "Built-in default",
    workspace: "Set by the workspace",
    person: "Your own choice",
  };
  return reading.locked ? `${base[reading.layer]} (locked)` : base[reading.layer];
}

/** Whether the person may change this value now. */
export function canChange(reading: Pick<SettingReading, "locked">): boolean { return !reading.locked; }

/** Whether the person has an own value they could remove. */
export function canReset(reading: Pick<SettingReading, "layer">): boolean { return reading.layer === "person"; }

export function showValue(value: SettingValue): string {
  return typeof value === "boolean" ? (value ? "On" : "Off") : String(value);
}
