import React, { useEffect, useState } from "react";
import type { SettingReading, SettingValue, SyncStatus } from "./contracts.gen";
import type { WorkspaceClient } from "./workspace-client";
import { errorMessage } from "./map-model";
import { SETTING_TEXT, syncLabel, canChange, canReset, settingTitle, showValue, sourceLabel } from "./settings-model";

// Preferences resolved through the layers (T073, P6): each shows its value
// and where the value comes from, and is read-only while the workspace has
// locked it.
export function LayeredSettings({ client }: { client: WorkspaceClient }) {
  const [readings, setReadings] = useState<SettingReading[] | null>(null);
  const [failure, setFailure] = useState("");
  const [busy, setBusy] = useState(false);
  const [sync, setSync] = useState<SyncStatus | null>(null);
  useEffect(() => { client.syncStatus().then(setSync, () => setSync(null)); }, [client, readings]);
  useEffect(() => { client.settings().then(setReadings, e => setFailure(errorMessage(e))); }, [client]);
  async function run(action: () => Promise<SettingReading[]>) {
    setBusy(true); setFailure("");
    try { setReadings(await action()); } catch (e) { setFailure(errorMessage(e)); } finally { setBusy(false); }
  }
  function control(reading: SettingReading) {
    const disabled = busy || !canChange(reading);
    const label = settingTitle(reading.key);
    const set = (value: SettingValue) => void run(() => client.setSetting(reading.key, value));
    if (typeof reading.value === "boolean") return <input type="checkbox" aria-label={label} disabled={disabled} checked={reading.value} onChange={e => set(e.target.checked)} />;
    if (typeof reading.value === "number") return <input type="number" aria-label={label} disabled={disabled} defaultValue={reading.value} key={`${reading.key}:${reading.value}`} onBlur={e => { const n = Number(e.target.value); if (Number.isInteger(n) && n !== reading.value) set(n); }} />;
    return <span>{showValue(reading.value)}</span>;
  }
  return <>
    <p className="muted">Your choices for how InfraWerf looks and behaves. Each shows where its value comes from; a workspace can lock a value, and then it cannot be changed here.</p>
    {sync && <p role="status" data-sync={sync.state}>{syncLabel(sync)}</p>}
    {failure && <p role="alert" className="error">{failure}</p>}
    {!readings && !failure && <p className="muted">Loading…</p>}
    {readings && <ul className="layered-settings">{readings.map(reading => <li key={reading.key}>
      <label>{settingTitle(reading.key)} {control(reading)}</label>
      <span className="muted"> {SETTING_TEXT[reading.key]?.help ?? ""} <strong data-layer={reading.layer}>{sourceLabel(reading)}</strong></span>
      {canReset(reading) && <button disabled={busy} onClick={() => void run(() => client.clearSetting(reading.key))}>Use the default</button>}
    </li>)}</ul>}
  </>;
}
