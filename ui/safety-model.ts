import type { PolicyEntry } from "./contracts.gen.ts";

// Text and small rules for Settings → Safety (T072). Nothing here draws.

export const PROFILES = ["strict", "balanced", "open"] as const;
export type ProfileName = (typeof PROFILES)[number];

export const PROFILE_TEXT: Record<ProfileName, { title: string; detail: string }> = {
  strict: { title: "Strict", detail: "Today's behaviour. Every limit stays at its built-in value." },
  balanced: { title: "Balanced", detail: "Higher limits for size, time and counts. Nothing about what a plugin may do changes." },
  open: { title: "Open", detail: "The highest limits. Still never gives a plugin keys, passwords, raw sessions, a shell or sudo." },
};

export const LEVEL_TEXT = {
  sandboxed: "Sandboxed: the policy's own limits",
  trusted: "Trusted: more computing room",
  owner: "Owner: the most room, and its page may reach the origins you list",
} as const;

export function profileTitle(word: string): string { return PROFILE_TEXT[word as ProfileName]?.title ?? word; }

/** The mark beside a setting, or empty when it is at the profile's value and the strict default. */
export function entryMark(entry: Pick<PolicyEntry, "loosened" | "changed_from_profile">): string {
  if (entry.changed_from_profile) return "Changed from profile";
  if (entry.loosened) return "Loosened by profile";
  return "";
}

/** Settings grouped for display, keeping the order the core gave. */
export function groupEntries(entries: PolicyEntry[]): { group: string; protects: string; entries: PolicyEntry[] }[] {
  const out: { group: string; protects: string; entries: PolicyEntry[] }[] = [];
  for (const entry of entries) {
    let found = out.find(item => item.group === entry.group);
    if (!found) { found = { group: entry.group, protects: entry.protects, entries: [] }; out.push(found); }
    found.entries.push(entry);
  }
  return out;
}

/** What the owner is told when a change cannot be made yet. */
export function changeBlock(pin: { set: boolean } | null): string {
  if (pin && !pin.set) return "Set a PIN first (Settings → PIN). Safety changes always need it.";
  return "";
}

/** The JSON the core expects for an edited value, or null when the text does not fit the setting. */
export function valueJson(entry: Pick<PolicyEntry, "default">, text: string): string | null {
  const shape = entry.default.trim();
  if (/^-?\d+$/.test(shape)) return /^\d+$/.test(text.trim()) ? text.trim() : null;
  if (shape === "true" || shape === "false") return text === "true" || text === "false" ? text : null;
  if (shape.startsWith("[") || shape.startsWith("{") || shape === "(none)" && /^[[{]/.test(text.trim())) {
    try { JSON.parse(text); return text; } catch { return null; }
  }
  return JSON.stringify(text);
}

/** How many loosened settings a plugin page should mention. */
export function loosenedNote(count: number): string {
  if (count === 0) return "";
  return count === 1 ? "1 safety setting is loosened." : `${count} safety settings are loosened.`;
}
