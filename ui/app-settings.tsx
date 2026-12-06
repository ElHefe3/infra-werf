import React, { useEffect, useState } from "react";
import { PinSettings } from "./pin";
import type { MapServer, MonitoringState } from "./contracts.gen";
import type { WorkspaceClient } from "./workspace-client";
import type { Bound } from "./extensions-model";
import { errorMessage } from "./map-model";
import { LayeredSettings } from "./layered-settings";
import { SafetySettings } from "./safety";
import { PluginActivitySection, PluginsSection } from "./plugins";
import { PluginStoreSection } from "./plugin-store";
import { missingSectionsNotice } from "./settings-model";

// Application-wide Settings (D055, T052): everything about InfraWerf itself
// that is not tied to one server. The core registers each section at the
// app_settings_section extension point; this file draws them. Settings about
// one server stay in that server's own Settings tab.

export type AppSettingsContext = {
  monitoring: MonitoringState | null;
  client: WorkspaceClient;
  /** A change is being saved; controls should wait. */
  busy: boolean;
  /** Runs a change, then reloads and reports the outcome in the screen's status line. */
  act: (action: () => Promise<unknown>, message: string) => Promise<void>;
  /** Shows the main menu and expands its categories (and docks any floating copy). */
  resetMenu: () => void;
  servers: MapServer[];
  /** The plugin whose page is open, if any. */
  pluginFocus: string | null;
  setPluginFocus: (id: string | null) => void;
};
export type AppSettingsRenderer = (context: AppSettingsContext) => React.ReactNode;

export const HISTORY_CHOICES = [200, 1000, 5000, 10000] as const;

export const appSettings: Record<string, AppSettingsRenderer> = {
  "builtin.app-settings.history-retention": ({ monitoring, client, busy, act }) => <>
    <p className="muted">How many recent reachability, inventory and lifecycle events InfraWerf keeps on this PC. Older events are removed.</p>
    <label className="history-retention">Keep recent history<select aria-label="History retention" disabled={busy || !monitoring} value={monitoring?.history_limit ?? 1000} onChange={e => void act(() => client.historyLimit(Number(e.target.value)), "History retention saved.")}>{HISTORY_CHOICES.map(n => <option key={n} value={n}>{n.toLocaleString()} events</option>)}</select></label>
  </>,
  "builtin.app-settings.ssh-discovery": ({ client, busy, act }) => <>
    <p className="muted">Discovery reads literal aliases from your primary SSH configuration every minute. Includes and wildcard aliases are excluded. Candidates are not contacted until you activate monitoring. Addresses are never used to merge server identities.</p>
    <button disabled={busy} onClick={() => void act(client.discoverServers, "SSH configuration checked for new candidates.")}>Discover configured servers</button>
  </>,
  "builtin.app-settings.plugins": ({ servers, pluginFocus, setPluginFocus }) => <PluginsSection servers={servers} focus={pluginFocus} setFocus={setPluginFocus} />,
  "builtin.app-settings.plugin-store": () => <PluginStoreSection />,
  "builtin.app-settings.plugin-activity": ({ servers }) => <PluginActivitySection servers={servers} />,
  "builtin.app-settings.preferences": ({ client }) => <LayeredSettings client={client} />,
  "builtin.app-settings.pin": () => <PinSettings />,
  "builtin.app-settings.safety": ({ client, servers }) => <SafetySettings client={client} />,
  "builtin.app-settings.menu-layout": ({ busy, act, resetMenu }) => <>
    <p className="muted">Hide or show the main menu with the button in its corner or Ctrl+B. Collapsed categories and whether the menu is shown are remembered on this PC.</p>
    <button disabled={busy} onClick={() => void act(async () => resetMenu(), "Menu layout reset.")}>Reset menu layout</button>
  </>,
};

/** Settings is split into pages (T066); each lists the sections it holds. */
export const SETTINGS_PAGES: { id: string; title: string; sections: string[] }[] = [
  { id: "general", title: "General", sections: ["builtin.app-settings.history-retention", "builtin.app-settings.preferences", "builtin.app-settings.ssh-discovery", "builtin.app-settings.menu-layout"] },
  { id: "pin", title: "PIN", sections: ["builtin.app-settings.pin"] },
  { id: "safety", title: "Safety", sections: ["builtin.app-settings.safety"] },
  { id: "plugins", title: "Plugins", sections: ["builtin.app-settings.plugins"] },
  { id: "store", title: "Plugin store", sections: ["builtin.app-settings.plugin-store"] },
  { id: "activity", title: "Plugin activity", sections: ["builtin.app-settings.plugin-activity"] },
];
const SECTION_TITLES: Record<string, string> = { "builtin.app-settings.history-retention": "History retention", "builtin.app-settings.preferences": "Preferences", "builtin.app-settings.ssh-discovery": "SSH alias discovery", "builtin.app-settings.menu-layout": "Menu layout" };
function titleOf(id: string, page: string): string { return SECTION_TITLES[id] ?? page; }
/** The page each section is on; anything not listed goes to "Other". */
export function pageOf(sectionId: string): string { return SETTINGS_PAGES.find(page => page.sections.includes(sectionId))?.id ?? "other"; }
// The page last shown, kept while InfraWerf runs.
let lastPage = "general";

export function SettingsScreen({ sections, monitoring, client, reload, resetMenu, servers, pluginFocus, setPluginFocus }: { sections: Bound<AppSettingsRenderer>[]; monitoring: MonitoringState | null; client: WorkspaceClient; reload: () => Promise<void>; resetMenu: () => void; servers: MapServer[]; pluginFocus: string | null; setPluginFocus: (id: string | null) => void }) {
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState("");
  const [message, setMessage] = useState("");
  async function act(action: () => Promise<unknown>, done: string) {
    setBusy(true); setFailure(""); setMessage("");
    try { await action(); await reload(); setMessage(done); }
    catch (e) { setFailure(errorMessage(e)); }
    finally { setBusy(false); }
  }
  const context: AppSettingsContext = { monitoring, client, busy, act, resetMenu, servers, pluginFocus, setPluginFocus };
  const pages = [...SETTINGS_PAGES, { id: "other", title: "Other", sections: [] }].filter(page => sections.some(section => pageOf(section.contribution.id) === page.id));
  const [page, setPageState] = useState(() => pluginFocus ? "plugins" : lastPage);
  const setPage = (next: string) => { lastPage = next; setPageState(next); setMessage(""); setFailure(""); };
  // Opening a plugin from elsewhere goes to the Plugins page.
  useEffect(() => { if (pluginFocus) { lastPage = "plugins"; setPageState("plugins"); } }, [pluginFocus]);
  const current = pages.find(entry => entry.id === page) ?? pages[0];
  const shown = sections.filter(section => pageOf(section.contribution.id) === current?.id);
  // Every built-in section should be here; say so plainly if one is not.
  const missing = missingSectionsNotice(SETTINGS_PAGES.flatMap(page => page.sections.map(id => ({ id, title: titleOf(id, page.title) }))), sections.map(section => section.contribution.id));
  return <div className="settings-screen settings-paged">
    <nav className="settings-nav" aria-label="Settings pages"><h2>Settings</h2>{pages.map(entry => <button key={entry.id} className={entry.id === current?.id ? "active" : ""} aria-current={entry.id === current?.id ? "page" : undefined} onClick={() => setPage(entry.id)}>{entry.title}</button>)}</nav>
    <div className="settings-page">
      {failure && <p className="form-error" role="alert">{failure}</p>}{message && <p role="status">{message}</p>}
      {missing && <p className="form-error" role="alert" data-missing-sections>{missing}</p>}
      {shown.map(({ contribution, renderer }) => <section className="settings-section" key={contribution.id} aria-label={contribution.title}><h3>{contribution.title}</h3>{renderer(context)}</section>)}
      {!sections.length && <p className="empty-copy">No application settings are available.</p>}
    </div>
  </div>;
}
