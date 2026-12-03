import React, { useEffect, useState } from "react";
import type { SettingReading, SettingValue, SyncStatus } from "./contracts.gen";
import type { WorkspaceClient } from "./workspace-client";
import { errorMessage } from "./map-model";
import { usePin } from "./pin";
import { SETTING_TEXT, SYNC_CHANGED, changeLabel, syncLabel, canChange, canReset, settingTitle, showValue, sourceLabel, unresolved, workspaceLabel } from "./settings-model";

// Preferences resolved through the layers (T073, P6): each shows its value
// and where the value comes from, and is read-only while the workspace has
// locked it. The owner can also set the workspace's own value, which is
// queued for sharing (T074); that needs the PIN, like the Safety page.
export function LayeredSettings({ client }: { client: WorkspaceClient }) {
  const [readings, setReadings] = useState<SettingReading[] | null>(null);
  const [failure, setFailure] = useState("");
  const [busy, setBusy] = useState(false);
  const [sync, setSync] = useState<SyncStatus | null>(null);
  const [lock, setLock] = useState<Record<string, boolean>>({});
  // Workspace values need the owner's PIN; with none set, say so instead.
  const noPin = usePin().status?.set === false;
  useEffect(() => { client.syncStatus().then(setSync, () => setSync(null)); }, [client, readings]);
  useEffect(() => { client.settings().then(setReadings, e => setFailure(errorMessage(e))); }, [client]);
  async function run(action: () => Promise<SettingReading[]>, shared = false) {
    setBusy(true); setFailure("");
    try { setReadings(await action()); if (shared) window.dispatchEvent(new Event(SYNC_CHANGED)); } catch (e) { setFailure(errorMessage(e)); } finally { setBusy(false); }
  }
  async function dismiss(id: string) {
    setBusy(true); setFailure("");
    try { setSync(await client.dismissSync(id)); window.dispatchEvent(new Event(SYNC_CHANGED)); } catch (e) { setFailure(errorMessage(e)); } finally { setBusy(false); }
  }
  function control(reading: SettingReading) {
    const disabled = busy || !canChange(reading);
    const label = settingTitle(reading.key);
    const set = (value: SettingValue) => void run(() => client.setSetting(reading.key, value));
    if (typeof reading.value === "boolean") return <input type="checkbox" aria-label={label} disabled={disabled} checked={reading.value} onChange={e => set(e.target.checked)} />;
    if (typeof reading.value === "number") return <input type="number" aria-label={label} disabled={disabled} defaultValue={reading.value} key={`${reading.key}:${reading.value}`} onBlur={e => { const n = Number(e.target.value); if (Number.isInteger(n) && n !== reading.value) set(n); }} />;
    return <span>{showValue(reading.value)}</span>;
  }
  function workspace(reading: SettingReading) {
    const title = settingTitle(reading.key);
    const locking = lock[reading.key] ?? reading.locked;
    return <div className="workspace-layer" role="group" aria-label={`Workspace value for ${title}`}>
      <span data-workspace-value>{workspaceLabel(reading)}</span>
      {reading.lockable && <label className="inline-check"><input type="checkbox" disabled={busy || noPin} checked={locking} onChange={e => setLock({ ...lock, [reading.key]: e.target.checked })} /> Lock it</label>}
      <button disabled={busy || noPin} title="Makes the value shown above the workspace's value, to be shared with a server when one is set up. Needs your PIN." onClick={() => void run(() => client.setWorkspaceSetting(reading.key, reading.value, reading.lockable && locking), true)}>Set {showValue(reading.value)} for the workspace</button>
      {reading.workspace !== null && <button disabled={busy || noPin} onClick={() => void run(() => client.clearWorkspaceSetting(reading.key), true)}>Remove workspace value</button>}
    </div>;
  }
  const open = sync ? unresolved(sync) : [];
  return <>
    <p className="muted">Your choices for how InfraWerf looks and behaves. Each shows where its value comes from; a workspace can lock a value, and then it cannot be changed here.</p>
    {sync && <p data-sync={sync.state}>{syncLabel(sync)}</p>}
    {noPin && <p className="muted" data-workspace-blocked>Set a PIN first (Settings → PIN) to change workspace values.</p>}
    {open.length > 0 && <ul className="sync-unresolved" aria-label="Changes the server refused or replaced">{open.map(change => <li key={change.id}><span>{changeLabel(change)}</span><button disabled={busy} onClick={() => void dismiss(change.id)}>Dismiss</button></li>)}</ul>}
    {failure && <p role="alert" className="error">{failure}</p>}
    {!readings && !failure && <p className="muted">Loading…</p>}
    {readings && <ul className="layered-settings">{readings.map(reading => <li key={reading.key}>
      <label>{settingTitle(reading.key)} {control(reading)}</label>
      <span className="muted"> {SETTING_TEXT[reading.key]?.help ?? ""} <strong data-layer={reading.layer}>{sourceLabel(reading)}</strong></span>
      {canReset(reading) && <button disabled={busy} onClick={() => void run(() => client.clearSetting(reading.key))}>Use the default</button>}
      {workspace(reading)}
    </li>)}</ul>}
  </>;
}
