import type { CloseMode, WorkItem, WorkKind, WorkState } from "./contracts.gen.ts";

// Work in progress and closing while busy (T075).

const PHRASES: Record<WorkKind, (n: number) => string> = {
  // One action can run several steps, so requests are not counted.
  request: () => "Finishing something you asked for",
  reachability_check: n => n === 1 ? "Checking whether a server responds" : `Checking whether ${n} servers respond`,
  live_check: n => n === 1 ? "Checking a server over SSH" : `Checking ${n} servers over SSH`,
  ssh_discovery: () => "Reading your SSH configuration",
  plugin_job: n => n === 1 ? "Running a plugin job" : `Running ${n} plugin jobs`,
  open_session: n => n === 1 ? "An open files or terminal session" : `${n} open files or terminal sessions`,
};

/** One line per kind of running work, in the order the core reports. */
export function workLines(items: readonly WorkItem[]): string[] {
  return items.filter(item => item.count > 0).map(item => PHRASES[item.kind](item.count));
}

export function isBusy(work: WorkState | null): boolean {
  return Boolean(work && work.items.some(item => item.count > 0));
}

/** The top bar's quiet label and its fuller description, or null when idle. */
export function workIndicator(work: WorkState | null): { text: string; detail: string } | null {
  if (!work || !isBusy(work)) return null;
  const lines = workLines(work.items);
  const text = work.closing === "stopping" ? "Stopping" : work.closing === "when_finished" ? "Closing when done" : "Working";
  return { text, detail: `InfraWerf is working: ${lines.join("; ")}.` };
}

export type CloseChoice = { mode: CloseMode; label: string; detail: string };

/** What the owner can choose when closing while work runs, in this order. */
export const CLOSE_CHOICES: readonly CloseChoice[] = [
  { mode: "none", label: "Keep InfraWerf open", detail: "Nothing changes; the work carries on." },
  { mode: "when_finished", label: "Close when finished", detail: "Starts nothing new in the background and closes by itself as soon as this work is done." },
  { mode: "stopping", label: "Stop the work and close", detail: "Stops checks and plugin jobs and closes open file and terminal sessions. Work stopped part-way is not saved, and unsaved file edits are discarded. Anything already done on a server stays done." },
];

/** The dialog's heading and lead-in for each stage of a close. */
export function closeStage(mode: CloseMode): { title: string; lead: string } {
  if (mode === "when_finished") return { title: "Closing when finished", lead: "InfraWerf will close by itself when this is done:" };
  if (mode === "stopping") return { title: "Stopping the work", lead: "InfraWerf closes as soon as this has stopped:" };
  return { title: "InfraWerf is still working", lead: "Closing now would interrupt this:" };
}

/**
 * Whether the indicator should show: only once work has run for `showAfter`
 * ms, and it stays for `hideAfter` ms after, so quick reads do not flicker.
 */
export function indicatorVisible(busySince: number | null, idleSince: number | null, now: number, showAfter = 800, hideAfter = 400): boolean {
  if (busySince !== null) return now - busySince >= showAfter;
  return idleSince !== null && now - idleSince < hideAfter;
}
