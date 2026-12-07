import React, { useCallback, useEffect, useState } from "react";
import type { CatalogSourceView, StoreEntryView, StoreState, UpdatePreview } from "./contracts.gen";
import { createWorkspaceClient } from "./workspace-client";
import { errorMessage } from "./map-model";
import { date } from "./workspace-parts";
import { problemText } from "./plugin-install";
import { describeChange, signerText, updatedMessage, updateVerdict } from "./plugin-install-model";
import { refreshRefusal, scheduleLabel, sourceStatus, STORE_SCHEDULES } from "./plugin-store-model";
const client = createWorkspaceClient();

// The plugin store (S22/F36, T085–T086). Catalogs are fetched only when you
// press Refresh or Check for updates, or on the schedule you set; the Rust
// core checks every catalog, archive and manifest. This page only shows
// what they list and asks for each install or update.

/** One plugin in a catalog: what it runs, shown before anything is downloaded. */
function StoreEntry({ source, item, busy, install, checkUpdate }: { source: CatalogSourceView; item: StoreEntryView; busy: boolean; install: () => void; checkUpdate: () => void }) {
  const entry = item.entry;
  const label = `${entry.name} from ${source.name ?? source.url}`;
  return <li className="store-entry" aria-label={label}>
    <div className="store-entry-head"><span><strong>{entry.name}</strong> <small>version {entry.version}</small></span>
      <span className="store-entry-state">{item.installed_version === null ? "Not installed" : item.newer ? `Installed: ${item.installed_version} · newer version here` : `Installed: ${item.installed_version}`}</span></div>
    {entry.description && <p>{entry.description}</p>}
    <p className="muted">{[entry.author && `By ${entry.author}`, entry.license, `plugin API ${entry.api_version}`].filter(Boolean).join(" · ")}</p>
    <details className="store-runs" open={item.installed_version === null}><summary>What it asks for and runs</summary>
      <p><strong>Asks for:</strong> {entry.capabilities.length ? entry.capabilities.map(capability => <code key={capability}>{capability}</code>) : "nothing"}</p>
      {entry.commands.length > 0 ? <ul aria-label={`Commands ${entry.name} runs`}>{entry.commands.map(command => <li key={command.id}><code>{command.argv.join(" ")}</code></li>)}</ul> : <p className="muted">It runs no commands of its own.</p>}
      <dl className="plugin-facts"><div><dt>Archive</dt><dd><code>{entry.archive}</code></dd></div><div><dt>Archive SHA-256</dt><dd><code>{entry.archive_sha256}</code></dd></div><div><dt>Signed by key</dt><dd><code>{entry.key_id}</code></dd></div></dl>
    </details>
    {!item.supported && <p className="form-error">Needs plugin API {entry.api_version}, newer than this InfraWerf supports. Update InfraWerf first.</p>}
    <div className="plugin-actions">
      {item.installed_version === null && <button className="primary" disabled={busy || !item.supported} aria-label={`Install ${entry.name}`} onClick={install}>Install</button>}
      {item.newer && (item.same_signer
        ? <button disabled={busy || !item.supported} aria-label={`Check update of ${entry.name}`} onClick={checkUpdate}>Check update</button>
        : <span className="muted">The installed version was not signed by this catalog's key, so it is not updated from here.</span>)}
    </div>
  </li>;
}

/** A checked update from a catalog: what changes, then apply (T046's reviewed update). */
function StoreUpdate({ preview, done, cancel }: { preview: UpdatePreview; done: (message: string) => void; cancel: () => void }) {
  const [working, setWorking] = useState(false), [failure, setFailure] = useState("");
  const diff = preview.diff;
  if (!diff || !preview.token) return null;
  async function apply() {
    setWorking(true); setFailure("");
    try {
      const result = await client.applyPluginUpdate(preview.token!, false);
      if (result.problem) setFailure(problemText(result.problem, "The installed version is unchanged."));
      else if (result.diff) done(updatedMessage(preview.plugin_name, result.diff));
    } catch (error) { setFailure(errorMessage(error)); }
    finally { setWorking(false); }
  }
  return <div className="update-diff" role="group" aria-label={`Update of ${preview.plugin_name}`}>
    <h5>{preview.plugin_name}: version {diff.from_version} → {diff.to_version}</h5>
    <p className={diff.needs_review ? "form-error" : "update-ok"}>{updateVerdict(diff)}</p>
    {diff.added_capabilities.length > 0 && <p><strong>Asks for more:</strong> {diff.added_capabilities.map(c => <code key={c}>{c}</code>)}</p>}
    {diff.removed_capabilities.length > 0 && <p><strong>No longer asks for:</strong> {diff.removed_capabilities.map(c => <code key={c}>{c}</code>)}</p>}
    {diff.contributions.length > 0 && <ul className="update-changes">{diff.contributions.map(change => <li key={change.id}>{describeChange(change)}{change.command && <code>{change.command}</code>}</li>)}</ul>}
    <p className="muted">{signerText(diff)}</p>
    {failure && <p className="form-error" role="alert">{failure}</p>}
    <div className="plugin-actions"><button disabled={working} onClick={() => { void client.discardPluginUpdate(preview.token!).catch(() => {}); cancel(); }}>Cancel</button>
      <button className="primary" disabled={working} onClick={() => void apply()}>{working ? "Applying…" : diff.needs_review ? "Apply and review again" : "Apply update"}</button></div>
  </div>;
}

function AddCatalog({ busy, added }: { busy: boolean; added: (state: StoreState) => void }) {
  const [url, setUrl] = useState(""), [key, setKey] = useState(""), [working, setWorking] = useState(false), [failure, setFailure] = useState("");
  async function send(event: React.FormEvent) {
    event.preventDefault();
    if (!url.trim().startsWith("https://")) { setFailure("A catalog's address starts with https://."); return; }
    setWorking(true); setFailure("");
    try {
      const result = await client.storeAddSource(url.trim(), key.trim());
      if (result.problem) setFailure(problemText(result.problem, "Nothing was added."));
      else if (result.state) { setUrl(""); setKey(""); added(result.state); }
    } catch (error) { setFailure(errorMessage(error)); }
    finally { setWorking(false); }
  }
  return <form className="plugin-install" aria-label="Add a catalog" onSubmit={send}>
    <h5>Add a catalog</h5>
    <p className="muted">A catalog is an index.json with an index.json.minisig signature beside it. Nothing is fetched until you press Refresh. A plugin from a catalog you add can be enabled only Read-only the first time.</p>
    <label>Catalog address<input aria-label="Catalog address" type="url" spellCheck={false} placeholder="https://example.org/index.json" value={url} disabled={busy || working} onChange={e => setUrl(e.target.value)} /></label>
    <label>Its minisign public key<input aria-label="Catalog public key" spellCheck={false} placeholder="RW…" value={key} disabled={busy || working} onChange={e => setKey(e.target.value)} /></label>
    {failure && <p className="form-error" role="alert">{failure}</p>}
    <button className="primary" disabled={busy || working}>{working ? "Adding…" : "Add catalog"}</button>
  </form>;
}

/** Settings → Plugin store. */
export function PluginStoreSection() {
  const [state, setState] = useState<StoreState | null>(null);
  const [busy, setBusy] = useState(false), [failure, setFailure] = useState(""), [message, setMessage] = useState("");
  const [preview, setPreview] = useState<UpdatePreview | null>(null);
  const run = useCallback(async (action: () => Promise<StoreState | string | null>, done: string | ((next: StoreState) => string)) => {
    setBusy(true); setFailure(""); setMessage("");
    try {
      const result = await action();
      if (typeof result === "string") setFailure(result);
      else { const next = result ?? await client.storeState(); setState(next); setMessage(typeof done === "string" ? done : done(next)); }
    } catch (error) { setFailure(errorMessage(error)); }
    finally { setBusy(false); }
  }, []);
  useEffect(() => { void run(client.storeState, ""); }, [run]);
  // A refused fetch comes back as saved state, not as an error.
  async function refresh(id: string | null, done: string | ((next: StoreState) => string)) {
    await run(async () => {
      const next = await client.storeRefresh(id);
      const refused = refreshRefusal(next.sources, id);
      if (refused) setState(next);
      return refused ?? next;
    }, done);
  }
  async function install(source: CatalogSourceView, item: StoreEntryView) {
    await run(async () => {
      const report = await client.storeInstall(source.id, item.entry.id);
      return report.problem ? problemText(report.problem, "Nothing was installed.") : null;
    }, `${item.entry.name} ${item.entry.version} installed. It is disabled: review and enable it under Plugins.`);
  }
  async function checkUpdate(source: CatalogSourceView, item: StoreEntryView) {
    setBusy(true); setFailure(""); setMessage("");
    try {
      const found = await client.storeUpdateCheck(source.id, item.entry.id);
      if (found.problem) setFailure(problemText(found.problem, "The installed version is unchanged."));
      else setPreview(found);
    } catch (error) { setFailure(errorMessage(error)); }
    finally { setBusy(false); }
  }
  return <div className="plugins plugin-store">
    <p className="muted">Install plugins from catalogs you chose. Every archive must match its catalog's SHA-256, signature and listed manifest, or it is refused. A plugin from the store arrives disabled and is reviewed exactly like one you install by hand.</p>
    {failure && <p className="form-error" role="alert">{failure}</p>}{message && <p role="status">{message}</p>}
    {preview && <StoreUpdate preview={preview} cancel={() => setPreview(null)} done={text => { setPreview(null); void run(client.storeState, text); }} />}
    {state && <>
      <div className="plugin-actions store-check">
        <button disabled={busy || !state.sources.length} onClick={() => void refresh(null, "Every catalog was fetched and checked.")}>Check for updates</button>
        <label>Check automatically <select aria-label="Scheduled update checks" value={state.check_every_hours ?? ""} disabled={busy} onChange={e => { const hours = e.target.value ? Number(e.target.value) : null; void run(() => client.storeSetSchedule(hours), hours ? `Catalogs will be checked ${scheduleLabel(hours).toLowerCase()}.` : "Scheduled update checks are off."); }}>
          <option value="">Off</option>{STORE_SCHEDULES.map(hours => <option key={hours} value={hours}>{scheduleLabel(hours)}</option>)}</select></label>
        <span className="muted">{state.last_check_at ? `Last checked ${date(state.last_check_at)}.` : "Not checked yet."} A scheduled check only fetches the catalogs; nothing is installed or updated without you.</span>
      </div>
      {state.sources.length === 0 && <p className="empty-copy">No catalogs yet. Add one below.</p>}
      {state.sources.map(source => <section key={source.id} className="store-source" aria-label={`Catalog ${source.name ?? source.url}`}>
        <h5>{source.name ?? "Not fetched yet"} {source.builtin && <span className="plugin-status enabled">Built in</span>}</h5>
        <p className="muted"><code>{source.url}</code> · key <code>{source.key_id}</code></p>
        <p className={source.problem ? "form-error" : "muted"}>{sourceStatus(source, date)}</p>
        <div className="plugin-actions"><button disabled={busy} aria-label={`Refresh ${source.name ?? source.url}`} onClick={() => void refresh(source.id, next => { const fetched = next.sources.find(s => s.id === source.id) ?? source; return `${fetched.name ?? fetched.url} fetched and checked.`; })}>Refresh</button>
          {!source.builtin && <button className="danger-button" disabled={busy} aria-label={`Remove catalog ${source.name ?? source.url}`} onClick={() => void run(() => client.storeRemoveSource(source.id), "Catalog removed. Plugins installed from it stay installed.")}>Remove catalog</button>}</div>
        {source.plugins.length > 0 && <ul className="store-entries" aria-label={`Plugins in ${source.name ?? source.url}`}>{source.plugins.map(item => <StoreEntry key={item.entry.id} source={source} item={item} busy={busy} install={() => void install(source, item)} checkUpdate={() => void checkUpdate(source, item)} />)}</ul>}
      </section>)}
      <AddCatalog busy={busy} added={next => { setState(next); setMessage("Catalog added. Press Refresh to fetch it."); }} />
    </>}
    {!state && !failure && <p className="muted">Reading catalogs…</p>}
  </div>;
}
