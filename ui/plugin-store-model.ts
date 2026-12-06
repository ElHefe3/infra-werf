import type { CatalogSourceView } from "./contracts.gen.ts";

/** The update-check schedules offered (T086); the core accepts only these. */
export const STORE_SCHEDULES = [6, 24, 168] as const;

export function scheduleLabel(hours: number): string {
  if (hours === 24) return "Every day";
  if (hours === 168) return "Every week";
  return `Every ${hours} hours`;
}

/** A catalog's last fetch, in one sentence. */
export function sourceStatus(source: CatalogSourceView, when: (at: string) => string): string {
  const count = source.plugins.length;
  const listed = `${count} ${count === 1 ? "plugin" : "plugins"}`;
  if (source.problem) {
    const kept = source.fetched_at ? ` Still showing what it listed on ${when(source.fetched_at)}.` : "";
    return `The last fetch was refused: ${source.problem.message}${kept}`;
  }
  if (!source.fetched_at) return "Not fetched yet. Press Refresh to fetch and check it.";
  return `Fetched and checked ${when(source.fetched_at)}: ${listed}.`;
}
