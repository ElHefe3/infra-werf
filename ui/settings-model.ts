// How a setting's source is shown (T073). Kept apart from any component so a
// unit test can pin the wording.
import type { SettingLayer, SettingReading, SettingValue, SyncStatus, WorkspaceSync } from "./contracts.gen.ts";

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

/** The words shown for each built-in setting. */
export const SETTING_TEXT: Record<string, { title: string; help: string }> = {
  "map.show_labels": { title: "Show labels on the map", help: "Draw each machine's name beside it." },
  "activity.page_size": { title: "Activity entries per page", help: "How many entries the activity list loads at once." },
};
export function settingTitle(key: string): string { return SETTING_TEXT[key]?.title ?? key; }

/** The workspace's sharing state in words, with how many changes wait. */
export function syncLabel(status: Pick<SyncStatus, "state" | "queued" | "server">): string {
  const waiting = status.queued === 1 ? "1 change" : `${status.queued} changes`;
  const words: Record<WorkspaceSync, string> = {
    local_only: "Local only: no server is set up.",
    not_yet_shared: `Not yet shared: ${waiting} waiting for a server.`,
    offline: `Offline: ${status.server ?? "the server"} cannot be reached; ${waiting} waiting.`,
    out_of_sync: "Out of sync: the server refused or replaced a change.",
    shared: `Shared with ${status.server ?? "the server"}.`,
  };
  return words[status.state];
}

/** Dispatched on `window` after a shared setting changes, so the top bar refreshes. */
export const SYNC_CHANGED = "infrawerf:sync-changed";

/** The workspace layer's own value for a setting, in words. */
export function workspaceLabel(reading: Pick<SettingReading, "workspace" | "locked">): string {
  if (reading.workspace === null) return "No workspace value.";
  return `Workspace value: ${showValue(reading.workspace)}${reading.locked ? ", locked" : ""}.`;
}

/** Changes the server refused or replaced that the owner has not dismissed. */
export function unresolved(status: Pick<SyncStatus, "changes">): SyncStatus["changes"] {
  return status.changes.filter(change => change.state === "rejected" || change.state === "replaced");
}

/** One refused or replaced change, in words. */
export function changeLabel(change: Pick<SyncStatus["changes"][number], "key" | "state" | "detail">): string {
  const what = settingTitle(change.key);
  return change.state === "rejected" ? `${what}: the server refused it (${change.detail}).` : `${what}: ${change.detail}; your value was replaced.`;
}

/** The mark the map's top bar shows for the workspace, or nothing when there is nothing to say. */
export function syncBadge(status: Pick<SyncStatus, "state" | "queued">): { text: string; tone: "ok" | "wait" | "warn" } | null {
  switch (status.state) {
    case "local_only": return null;
    case "shared": return { text: "Shared", tone: "ok" };
    case "not_yet_shared": return { text: `Not yet shared (${status.queued})`, tone: "wait" };
    case "offline": return { text: `Server offline (${status.queued})`, tone: "warn" };
    case "out_of_sync": return { text: "Out of sync", tone: "warn" };
  }
}

/**
 * InfraWerf's own Settings sections that did not arrive. The core always
 * registers them, so a gap means the interface was handed something else;
 * the notice names what is missing and what came, to tell the developer.
 */
export function missingSectionsNotice(expected: readonly { id: string; title: string }[], present: readonly string[]): string | null {
  const missing = expected.filter(section => !present.includes(section.id));
  if (!missing.length) return null;
  return `Some of InfraWerf's own settings did not load: ${missing.map(s => s.title).join(", ")}. Quit and reopen InfraWerf. If this happens again, tell the developer: ${present.length} sections arrived (${present.join(", ") || "none"}).`;
}
