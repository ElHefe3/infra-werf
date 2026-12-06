import React, { useCallback, useEffect, useState } from "react";
import type { Capability, CapabilityKind, ExtensionPoint, MapServer, PluginActivity, PluginActivityLog, PluginsState, PluginStatus, PluginView, Refusal, TrustLevel } from "./contracts.gen";
import { date } from "./workspace-parts";
import { commandLine, SOURCE as PARAMETER_SOURCE } from "./plugin-data";
import type { PackCommand } from "./contracts.gen";
import { createWorkspaceClient } from "./workspace-client";
import { errorMessage } from "./map-model";
import { InstallForm, InstallRecord, UpdatePanel } from "./plugin-install";
import { JobConsent, JobSettings } from "./plugin-jobs";
import { loosenedNote } from "./safety-model";

// Plugin permissions (S12/F20/T041). The Rust core finds plugins, stores what
// the owner allowed and enforces it; these screens only show and edit that.
// Each plugin has one page, and it is the only place its permissions change.

const client = createWorkspaceClient();

export const TRUST_LEVELS: { value: TrustLevel; label: string; detail: string }[] = [
  { value: "read_only", label: "Read-only", detail: "May read and observe on the servers you allow. Every change is refused." },
  { value: "confirm_changes", label: "Changes with confirmation", detail: "May make the changes you allow, and asks you to confirm each one." },
  { value: "trusted_automation", label: "Trusted automation", detail: "May make the changes you allow without asking each time." },
];
const trustLabel = (trust: TrustLevel | null) => TRUST_LEVELS.find(level => level.value === trust)?.label ?? "";
const KIND: Record<CapabilityKind, string> = { read: "Reads", change: "Changes", elevation: "Sudo" };
const POINT: Record<ExtensionPoint, string> = {
  workspace_tab: "a tab in a server's workspace", server_badge: "a badge on a server's card", settings_section: "a section of a server's Settings tab",
  app_settings_section: "a section of this Settings screen", menu_item: "an entry in the main menu", collector: "an inventory collector",
  health_check: "a reachability check", operation: "an operation on a server",
  remote_app: "an application in a server's Apps list", relationship_kind: "a kind of relationship for your map", job: "a job that runs the plugin's own logic",
};
const REFUSAL: Record<Refusal, string> = {
  unknown_plugin: "the plugin is not installed", plugin_disabled: "the plugin is not enabled", changed_since_review: "the plugin changed after you reviewed it",
  unknown_server: "the server is not on your map", not_requested: "the plugin never asked for it", not_granted: "it is not allowed on this server",
  trust_too_low: "the plugin is read-only", no_elevation_exception: "sudo cannot be given to a plugin", all_plugins_off: "all plugins are turned off",
  files_changed: "its files changed after it was installed",
};
const OWNER_ACTION: Record<string, string> = {
  enable: "Enabled by you", disable: "Disabled by you", set_permissions: "Permissions set by you", revoke_trusted_automation: "Trusted automation revoked by you",
  all_plugins_off: "All plugins turned off by you", all_plugins_on: "Plugins turned back on by you",
  install: "Installed by you", remove: "Removed by you, with its permissions", update: "Updated by you", open_view: "View opened by you",
  set_schedule: "Schedule set by you", elevation_exception: "Sudo exception changed by you",
  set_policy_profile: "Safety profile changed by you", set_policy_value: "Safety setting changed by you", set_safety_level: "Safety level changed by you",
  add_catalog: "Catalog added by you", remove_catalog: "Catalog removed by you", set_update_checks: "Scheduled update checks set by you",
};
const SOURCE: Record<string, string> = { folder: "From a folder", archive: "From an archive file", address: "From an HTTPS address" };
const RUN_OUTCOME: Record<string, string> = { done: "Finished", cancelled: "Cancelled: its permissions changed while it ran", failed: "Failed: nothing was read", refused: "Refused: the plugin is not installed" };
/** How a pack command's output is read, in a sentence for the owner. */
export function describeExtract(command: PackCommand): string {
  const extract = command.extract;
  const read = extract.kind === "line" ? `Reads line ${extract.line ?? 1} of the output as one value`
    : extract.kind === "json" ? `Reads the value at ${extract.path} from JSON output`
    : `Reads the output as a table with the columns ${extract.columns.join(", ")}`;
  return command.healthy ? `${read}. Healthy when it is ${command.healthy.join(" or ")}.` : `${read}.`;
}
/** One log entry as two phrases: what happened and how it ended. */
export function describeActivity(entry: PluginActivity): { action: string; outcome: string } {
  if (entry.action === "open_app") return { action: entry.outcome === "refused" ? "Asked to open an application" : `Opened its application "${entry.detail}"`, outcome: ({ done: "Opened through a private tunnel", cancelled: "Closed: its permissions changed while it opened", failed: "Failed: no tunnel was opened" } as Record<string, string>)[entry.outcome] ?? entry.outcome };
  if (entry.action === "job_run") return { action: `Ran its job "${entry.detail.split(":")[0]}"`, outcome: entry.detail.split(": ").slice(1).join(": ") || entry.outcome };
  if (entry.action === "job_action") { const [action, workload, word] = entry.detail.split(": "); return { action: `Its job asked to "${action}"${workload ? ` ${workload}` : ""}`, outcome: word ?? entry.outcome }; }
  if (entry.action === "set_schedule" && entry.outcome === "failed") return { action: "Schedule paused", outcome: entry.detail };
  if (entry.action === "view_blocked") return { action: "Its view tried something not allowed", outcome: `Blocked: ${entry.detail}` };
  if (entry.action === "view_request") return entry.detail.endsWith(": declined by you")
    ? { action: `Its view asked to run "${entry.detail.slice(0, -": declined by you".length)}"`, outcome: "Declined by you" }
    : { action: `Its view asked to run "${entry.detail}"`, outcome: entry.outcome === "refused" ? "Refused: not allowed on this server" : "Shown to you to decide" };
  if (entry.action === "run_command") return { action: entry.outcome === "refused" ? "Asked to run a command" : `Ran its command "${entry.detail}"`, outcome: RUN_OUTCOME[entry.outcome] ?? entry.outcome };
  if (entry.action === "fetch_catalog") {
    const scheduled = entry.detail.startsWith("Scheduled check: "), detail = scheduled ? entry.detail.slice("Scheduled check: ".length) : entry.detail;
    return { action: scheduled ? "Fetched a catalog on schedule" : "Fetched a catalog for you", outcome: entry.outcome === "done" ? detail : `Refused: ${detail}` };
  }
  if (entry.action === "add_catalog" || entry.action === "remove_catalog" || entry.action === "set_update_checks") return { action: OWNER_ACTION[entry.action], outcome: entry.detail };
  const owner = OWNER_ACTION[entry.action];
  if (owner) return { action: owner, outcome: entry.action === "enable" ? trustLabel(entry.detail as TrustLevel) : entry.action === "set_permissions" ? (entry.detail || "Everything withdrawn") : entry.action === "revoke_trusted_automation" ? "Now: changes with confirmation" : entry.action === "install" ? `${SOURCE[entry.detail] ?? entry.detail} · disabled until you enable it` : entry.action === "set_schedule" || entry.action === "elevation_exception" || entry.action.startsWith("set_policy_") || entry.action === "set_safety_level" ? entry.detail : entry.action === "update" ? (entry.outcome === "failed" ? `Not applied (${entry.detail}); the installed version is unchanged` : `Version ${entry.detail}`) : "" };
  const outcome = entry.outcome === "allowed" ? "Allowed" : entry.outcome === "needs_confirmation" ? "Allowed after your confirmation" : `Refused: ${REFUSAL[entry.detail as Refusal] ?? entry.detail}`;
  return { action: `Asked to use ${entry.action}`, outcome };
}
function ActivityTable({ entries, servers, label }: { entries: PluginActivity[]; servers: MapServer[]; label: string }) {
  if (!entries.length) return <p className="empty-copy">Nothing recorded yet.</p>;
  return <table className="plugin-activity" aria-label={label}><thead><tr><th>When</th><th>Plugin</th><th>Server</th><th>What</th><th>Result</th></tr></thead>
    <tbody>{entries.map(entry => { const text = describeActivity(entry); return <tr key={entry.id} className={entry.outcome}><td><time dateTime={entry.at}>{date(entry.at)}</time></td><td>{entry.plugin_name}</td><td>{entry.server_id ? servers.find(server => server.id === entry.server_id)?.name ?? "Removed server" : "—"}</td><td>{text.action}</td><td>{text.outcome}</td></tr>; })}</tbody></table>;
}

export function statusLabel(status: PluginStatus, trust: TrustLevel | null, allOff = false): string {
  if (allOff) return status === "enabled" ? `Off with all plugins · ${trustLabel(trust)} when on` : "Not enabled";
  if (status === "enabled") return `Enabled · ${trustLabel(trust)}`;
  if (status === "changed_since_review") return "Changed since you reviewed it · switched off";
  if (status === "files_changed") return "Files changed since it was installed · switched off";
  return "Not enabled";
}

function RemovePlugin({ name, folder, busy, run, done, short = false }: { name: string; folder: string; busy: boolean; run: (action: () => Promise<PluginsState>, done: string) => Promise<void>; done?: () => void; short?: boolean }) {
  const [asking, setAsking] = useState(false);
  if (!asking) return <button className="danger" disabled={busy} aria-label={`Remove ${name}`} onClick={() => setAsking(true)}>{short ? "Remove" : `Remove ${name}`}</button>;
  return <div className="plugin-remove" role="group" aria-label={`Remove ${name}?`}>
    <p>Remove <strong>{name}</strong>? Its folder <code>{folder}</code> is deleted from the plugins folder, and its trust level and permissions on every server are forgotten. Its activity history is kept. This cannot be undone; you can install it again later.</p>
    <div className="plugin-actions"><button disabled={busy} onClick={() => setAsking(false)}>Keep it</button><button className="danger-button" disabled={busy} onClick={() => void run(() => client.removePlugin(folder), `${name} removed.`).then(() => done?.())}>Remove permanently</button></div>
  </div>;
}

/** Short names for permission checkboxes; the full sentence is the accessible name and tooltip. */
const SHORT: Partial<Record<Capability, string>> = {
  read_saved_state: "Saved data", ssh_session: "SSH", run_approved_command: "Read-only commands", loopback_tunnel: "App tunnels",
  control_workloads: "Control workloads", write_files: "Write files", interactive_terminal: "Terminal", edit_map: "Edit map",
  network_probe: "Network checks", read_files: "Read files", transfer_files: "Transfers",
};
const shortName = (entry: { capability: Capability; summary: string }) => SHORT[entry.capability] ?? entry.capability.replaceAll("_", " ");

/** One contribution in a line, with its command or effect behind a disclosure. */
function Contribution({ entry, plugin }: { entry: PluginView["contributions"][number]; plugin: PluginView }) {
  const detail = entry.command ? <span className="pack-shown">Runs exactly this on a server, only when you press Run{plugin.contributions.some(other => other.job) ? " or its job runs" : ""}: <code aria-label={`${entry.title} command`}>{commandLine(entry.command.argv)}</code>
      {entry.command.parameters?.map(parameter => <small key={parameter.name}>{`{${parameter.name}}`} is a {PARAMETER_SOURCE[parameter.source] ?? parameter.source} you choose from that server’s inventory.{entry.command!.argv.some(argument => argument.includes(`{${parameter.name}:stem}`)) ? ` {${parameter.name}:stem} is its name without the last .suffix.` : ""}</small>)}<small>{describeExtract(entry.command)} No shell reads the command, and it cannot use sudo.</small>{entry.command.argv.slice(1).some(argument => /[*?[\]]/.test(argument)) && <small aria-label={`${entry.title} patterns`}>Its * ? and [...] match names: the program does the matching, and no shell reads them.</small>}{(entry.command.ok_exit_codes ?? []).length > 0 && <small aria-label={`${entry.title} exit codes`}>Exit code{(entry.command.ok_exit_codes ?? []).length === 1 ? "" : "s"} {(entry.command.ok_exit_codes ?? []).join(", ")} also mean{(entry.command.ok_exit_codes ?? []).length === 1 ? "s" : ""} it ran normally; its output is read as usual.</small>}{entry.workload_kind && <small>Shows each row as a workload named by its {entry.workload_kind.name_column} column{entry.workload_kind.state_column ? `, with its ${entry.workload_kind.state_column} as the state` : ""}.</small>}</span>
    : entry.app ? <span className="pack-shown">Opens <code aria-label={`${entry.title} address`}>localhost:{entry.app.port}{entry.app.path ?? "/"}</code> on the server, through the same private tunnel as any application, only when you press Open. It cannot reach another machine.</span>
    : entry.badge ? <span className="pack-shown"><small>Shows the latest result of “{plugin.contributions.find(other => other.id === entry.badge!.observation)?.title ?? entry.badge.observation}” on each server card. It never runs the command itself.</small></span>
    : entry.job ? <JobConsent job={entry.job} />
    : entry.view ? <span className="pack-shown"><small>Its own page, <code>{entry.view.entry}</code>, shown in a tab isolated from InfraWerf. It sees only what you allow it on a server, and anything it asks to run is shown to you first.</small></span>
    : entry.relationship ? <span className="pack-shown"><small>A {entry.relationship.line ?? "solid"} {entry.relationship.color ?? "green"} line you can choose when documenting a relationship. It applies nothing.</small></span>
    : null;
  return <li>{detail ? <details><summary><strong>{entry.title}</strong><span>{POINT[entry.point]}</span></summary>{detail}</details> : <div className="plugin-add-line"><strong>{entry.title}</strong><span>{POINT[entry.point]}</span></div>}</li>;
}

function PluginPage({ plugin, servers, busy, run, back, leave, allOff, activity }: { leave: () => void; plugin: PluginView; servers: MapServer[]; busy: boolean; run: (action: () => Promise<PluginsState>, done: string) => Promise<void>; back: () => void; allOff: boolean; activity: PluginActivity[] }) {
  const [choice, setChoice] = useState<TrustLevel | null>(null);
  const [updating, setUpdating] = useState(false);
  const [loosened, setLoosened] = useState(0);
  useEffect(() => { client.policy().then(policy => setLoosened(policy.loosened_count), () => setLoosened(0)); }, [plugin.id, plugin.safety_level]);
  // A new review starts with nothing chosen.
  useEffect(() => setChoice(null), [plugin.id, plugin.status]);
  const grantable = plugin.capabilities.filter(entry => entry.kind !== "elevation");
  const asksSudo = plugin.capabilities.some(entry => entry.kind === "elevation");
  const allowedOn = (serverId: string): Capability[] => plugin.grants.find(grant => grant.server_id === serverId)?.capabilities ?? [];
  const setGrant = (server: MapServer, capabilities: Capability[], done: string) => run(() => client.setPluginGrant(plugin.id, server.id, capabilities), done);
  return <section className="plugin-page" aria-label={`${plugin.name} plugin`}>
    <button className="text-button" onClick={back}>← All plugins</button>
    <header className="plugin-head">
      <div><h4>{plugin.name} <small>version {plugin.version}</small></h4>{plugin.description && <p className="muted">{plugin.description}</p>}
        <p className={`plugin-status ${plugin.status}`}><strong>Status:</strong> {statusLabel(plugin.status, plugin.trust, allOff)}</p></div>
      <div className="plugin-head-actions">
        {plugin.status === "enabled" && <button disabled={busy} onClick={() => void run(() => client.disablePlugin(plugin.id), `${plugin.name} disabled.`)}>Disable plugin</button>}
        <button disabled={busy} aria-expanded={updating} onClick={() => setUpdating(open => !open)}>Update…</button>
        <RemovePlugin name={plugin.name} folder={plugin.folder} busy={busy} run={run} done={leave} />
      </div>
    </header>
    {updating && <UpdatePanel pluginId={plugin.id} name={plugin.name} busy={busy} updated={message => { setUpdating(false); void run(client.plugins, message); }} />}

    {plugin.status === "files_changed" ? <p className="form-error" role="alert">This plugin’s files no longer match what was installed, so nothing it asks for is allowed. Remove it and install it again from a source you trust.</p> : plugin.status === "enabled" ? <div className="plugin-trust">
      <p><strong>{trustLabel(plugin.trust)}.</strong> {TRUST_LEVELS.find(level => level.value === plugin.trust)?.detail} <span className="muted">To give more trust, disable the plugin and enable it again.</span></p>
      {plugin.trust === "trusted_automation" && <button disabled={busy} onClick={() => void run(() => client.revokeTrustedAutomation(plugin.id), `Trusted automation revoked for ${plugin.name}. Each change now needs your confirmation.`)}>Revoke trusted automation</button>}
    </div> : <div className="plugin-trust">
      {plugin.status === "changed_since_review" && <p className="form-error" role="alert">This plugin changed after you enabled it, so it has been switched off. Review what changed below, then enable it again.</p>}
      <fieldset className="trust-choice"><legend>Choose how far this plugin may act. Nothing is chosen for you.</legend>
        {plugin.read_only_first && <p className="muted" role="note">Installed from a catalog you added: the first time, it can be enabled Read-only only. You can give it more trust later.</p>}
        {TRUST_LEVELS.filter(level => !plugin.read_only_first || level.value === "read_only").map(level => <label key={level.value} title={level.detail}><input type="radio" name={`trust-${plugin.id}`} value={level.value} checked={choice === level.value} disabled={busy} onChange={() => setChoice(level.value)} /><span><strong>{level.label}</strong><small>{level.detail}</small></span></label>)}
      </fieldset>
      <button className="primary" disabled={busy || !choice} onClick={() => { if (choice) void run(() => client.enablePlugin(plugin.id, choice), `${plugin.name} enabled: ${trustLabel(choice)}.`); }}>Enable plugin</button>
    </div>}

    <h5>Servers</h5>
    {!servers.length ? <p className="empty-copy">Add a server to your map first.</p> : <p className="muted">Nothing is allowed on a server until you tick it here.</p>}
    <div className="plugin-servers">{servers.map(server => { const allowed = allowedOn(server.id); return <section className="plugin-server" key={server.id} aria-label={`Permissions on ${server.name}`}>
      <header><strong title={server.host}>{server.name}</strong><span className="count">{allowed.length} of {grantable.length} allowed</span>
        <span className="plugin-grants">{grantable.map(entry => <label key={entry.capability} title={entry.summary}><input type="checkbox" aria-label={entry.summary} disabled={busy} checked={allowed.includes(entry.capability)} onChange={event => void setGrant(server, event.target.checked ? [...allowed, entry.capability] : allowed.filter(item => item !== entry.capability), `Permissions on ${server.name} saved.`)} /><span aria-hidden>{shortName(entry)}</span></label>)}</span>
        <button disabled={busy || allowed.length === grantable.length} aria-label={`Allow all on ${server.name}`} onClick={() => void setGrant(server, grantable.map(entry => entry.capability), `Everything allowed on ${server.name}.`)}>All</button>
        <button disabled={busy || !allowed.length} aria-label={`Withdraw all on ${server.name}`} onClick={() => void setGrant(server, [], `Everything withdrawn on ${server.name}.`)}>None</button></header>
      <JobSettings pluginId={plugin.id} server={server} busy={busy} />
    </section>; })}</div>

    <section className="plugin-level" aria-label="Safety level"><h5>Safety level</h5>
      <p><strong data-level={plugin.safety_level}>{plugin.safety_level === "owner" ? "Owner" : plugin.safety_level === "trusted" ? "Trusted" : "Sandboxed"}</strong>{plugin.safety_level === "sandboxed" ? ": the policy's own limits apply." : ": these values differ from the policy."}</p>
      {plugin.safety_effects.length > 0 && <ul aria-label="What this level changes">{plugin.safety_effects.map(line => <li key={line}>{line}</li>)}</ul>}
      {plugin.safety_level === "owner" && <p className="muted">Owner level is only for plugins you installed yourself. Keys, passwords and raw sessions are never available to a plugin at any level.</p>}
      {loosened > 0 && <p className="loosened-note" data-loosened={loosened}>{loosenedNote(loosened)} They apply to this plugin; see Settings → Safety.</p>}
      <p className="muted">A level is changed from the Safety page, with your PIN. A plugin cannot change its own.</p></section>

    <details className="plugin-more"><summary>What it adds <span className="count">{plugin.contributions.length}</span></summary>
      <ul className="plugin-adds">{plugin.contributions.map(entry => <Contribution key={entry.id} entry={entry} plugin={plugin} />)}</ul></details>
    <details className="plugin-more"><summary>What it asks for <span className="count">{plugin.capabilities.length}</span></summary>
      <p className="muted">This is everything the plugin can ever use, and only on the servers where you allow it.</p>
      <ul className="plugin-asks" aria-label="Requested capabilities">{plugin.capabilities.map(entry => <li key={entry.capability}><span className={`kind ${entry.kind}`}>{KIND[entry.kind]}</span><span>{entry.summary}<small>Used by: {entry.used_by.join(", ")} · <code>{entry.capability}</code></small></span></li>)}</ul>
      {asksSudo && <p className="muted">Sudo is never part of a trust level. This plugin asks for it, and it stays refused: InfraWerf cannot yet grant sudo to a plugin.</p>}</details>
    <details className="plugin-more"><summary>About and installation</summary>
      <dl className="plugin-facts"><div><dt>Identifier</dt><dd><code>{plugin.id}</code></dd></div>{plugin.author && <div><dt>Author</dt><dd>{plugin.author}</dd></div>}{plugin.license && <div><dt>Licence</dt><dd>{plugin.license}</dd></div>}{plugin.homepage && <div><dt>Homepage</dt><dd>{plugin.homepage}</dd></div>}<div><dt>Folder</dt><dd>{plugin.folder}</dd></div></dl>
      {plugin.install ? <InstallRecord record={plugin.install} /> : <p className="muted">Placed in the plugins folder by hand, so InfraWerf has no recorded hash for it. Install it from a file or address to have its files checked at every start-up.</p>}</details>
    <details className="plugin-more"><summary>Recent activity <span className="count">{activity.length}</span></summary>
      <ActivityTable entries={activity} servers={servers} label={`${plugin.name} recent activity`} /></details>
  </section>;
}

/** The Plugins section of the application Settings screen: the list, and one page per plugin. */
export function PluginsSection({ servers, focus, setFocus }: { servers: MapServer[]; focus: string | null; setFocus: (id: string | null) => void }) {
  const [state, setState] = useState<PluginsState | null>(null);
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState("");
  const [message, setMessage] = useState("");
  const [activity, setActivity] = useState<PluginActivity[]>([]);
  const run = useCallback(async (action: () => Promise<PluginsState>, done: string) => {
    setBusy(true); setFailure(""); setMessage("");
    try { setState(await action()); setActivity((await client.pluginActivity(200)).entries); setMessage(done); }
    catch (error) { setFailure(errorMessage(error)); }
    finally { setBusy(false); }
  }, []);
  useEffect(() => { void run(client.plugins, ""); }, [run]);
  const selected = state?.plugins.find(plugin => plugin.id === focus) ?? null;
  return <div className="plugins">
    {failure && <p className="form-error" role="alert">{failure}</p>}{message && <p role="status">{message}</p>}
    {state?.all_off && <p className="form-error" role="alert">All plugins are turned off. Nothing any plugin asks for is allowed until you turn them back on.</p>}
    {!state ? <p className="muted">Looking for plugins…</p> : selected ? <PluginPage plugin={selected} servers={servers} busy={busy} run={run} allOff={state.all_off} activity={activity.filter(entry => entry.plugin_id === selected.id).slice(0, 10)} back={() => { setMessage(""); setFocus(null); }} leave={() => setFocus(null)} /> : <>
      <p className="muted">Plugins add to InfraWerf. Finding a plugin allows nothing: you choose what each one may do, on which servers, on its own page.</p>
      <div className="plugin-actions">{state.all_off
        ? <button className="primary" disabled={busy} onClick={() => void run(() => client.setAllPluginsOff(false), "Plugins are back on, with the permissions you had set.")}>Turn plugins back on</button>
        : <button className="danger-button" disabled={busy} onClick={() => void run(() => client.setAllPluginsOff(true), "All plugins are off.")}>Turn all plugins off</button>}
        <span className="muted">One switch for every plugin. Your settings are kept.</span></div>
      {state.plugins.length ? <ul className="plugin-list" aria-label="Installed plugins">{state.plugins.map(plugin => <li key={plugin.id}><div><span><strong>{plugin.name}</strong> <small>version {plugin.version}</small></span><span className={`plugin-status ${state.all_off ? "disabled" : plugin.status}`}>{statusLabel(plugin.status, plugin.trust, state.all_off)} · allowed on {plugin.grants.length} {plugin.grants.length === 1 ? "server" : "servers"}</span></div><span className="plugin-row-actions"><button aria-label={`Configure ${plugin.name}`} onClick={() => { setMessage(""); setFocus(plugin.id); }}>Configure</button><RemovePlugin name={plugin.name} folder={plugin.folder} busy={busy} run={run} short /></span></li>)}</ul>
        : <p className="empty-copy">No plugins found.</p>}
      <p className="muted plugin-folder-note">Plugins folder: <code>{state.directory}</code> <button className="text-button" disabled={busy} onClick={() => void run(client.plugins, "Plugin folder read again.")}>Look again</button></p>
      {state.invalid.length > 0 && <><h5>Folders that are not usable plugins</h5><ul className="plugin-invalid" aria-label="Unusable plugin folders">{state.invalid.map(entry => <li key={entry.folder}><strong>{entry.folder}</strong>{entry.problems.map((problem, index) => <code key={index}>{problem}</code>)}<RemovePlugin name={entry.folder} folder={entry.folder} busy={busy} run={run} /></li>)}</ul></>}
      <InstallForm busy={busy} installed={report => void run(client.plugins, `${report.plugin_name} installed. It is disabled: open its page to review and enable it.`)} updated={message => void run(client.plugins, message)} />
    </>}
  </div>;
}

/** The plugin activity log: every plugin call the core answered and every change you made to a plugin. */
export function PluginActivitySection({ servers }: { servers: MapServer[] }) {
  const [log, setLog] = useState<PluginActivityLog | null>(null);
  const [failure, setFailure] = useState("");
  const load = useCallback(() => { setFailure(""); client.pluginActivity(200).then(setLog, error => setFailure(errorMessage(error))); }, []);
  useEffect(load, [load]);
  return <div className="plugins">
    <p className="muted">Every time a plugin asked to use something, with what InfraWerf answered, and every change you made to a plugin. It records names and outcomes only: never command output, file contents or credentials.{log && ` The newest ${log.kept.toLocaleString()} entries are kept (History retention); the latest ${Math.min(200, log.kept)} are shown.`}</p>
    {failure && <p className="form-error" role="alert">{failure}</p>}
    <button onClick={load}>Refresh activity</button>
    {log && <ActivityTable entries={log.entries} servers={servers} label="Plugin activity log" />}
  </div>;
}

/** Read-only list for a server's Settings tab. Permissions are changed on the plugin's page. */
export function ServerPlugins({ server, openPlugin }: { server: MapServer; openPlugin: (id: string) => void }) {
  const [state, setState] = useState<PluginsState | null>(null);
  const [failure, setFailure] = useState("");
  useEffect(() => { let current = true; client.plugins().then(value => { if (current) setState(value); }, error => { if (current) setFailure(errorMessage(error)); }); return () => { current = false; }; }, [server.id]);
  const allowed = state?.plugins.map(plugin => ({ plugin, capabilities: plugin.grants.find(grant => grant.server_id === server.id)?.capabilities ?? [] })).filter(entry => entry.capabilities.length) ?? [];
  return <section className="server-plugins" aria-label="Plugins on this server"><h3>Plugins on this server</h3>
    <p className="muted">What each plugin is allowed to use on {server.name}. Permissions are changed on the plugin’s own page in Settings.</p>
    {failure && <p className="form-error" role="alert">{failure}</p>}
    {state && !allowed.length && <p className="empty-copy">No plugin is allowed on this server.</p>}
    {allowed.length > 0 && <ul className="plugin-list">{allowed.map(({ plugin, capabilities }) => <li key={plugin.id}><div><strong>{plugin.name}</strong><span className={`plugin-status ${plugin.status}`}>{statusLabel(plugin.status, plugin.trust)}</span><small>{capabilities.join(", ")}</small></div><button aria-label={`Open ${plugin.name} plugin settings`} onClick={() => openPlugin(plugin.id)}>Open plugin settings</button></li>)}</ul>}
  </section>;
}
