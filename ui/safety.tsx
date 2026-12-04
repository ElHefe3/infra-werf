import React, { useEffect, useState } from "react";
import type { PluginsState, PolicyState } from "./contracts.gen";
import type { WorkspaceClient } from "./workspace-client";
import { errorMessage } from "./map-model";
import { usePin } from "./pin";
import { LEVEL_TEXT, PROFILES, PROFILE_TEXT, changeBlock, entryMark, groupEntries, loosenedNote, profileTitle, valueJson } from "./safety-model";

// Settings → Safety (T072, P2, P5). The simple choice first (a profile), then
// every setting with its default and what it protects, then the raw policy.
// Changes need the owner's PIN; the core asks for it when a change is made.
export function SafetySettings({ client }: { client: WorkspaceClient }) {
  const [state, setState] = useState<PolicyState | null>(null);
  const [plugins, setPlugins] = useState<PluginsState | null>(null);
  const [failure, setFailure] = useState(""), [message, setMessage] = useState(""), [busy, setBusy] = useState(false);
  const [edit, setEdit] = useState<Record<string, string>>({});
  const { status } = usePin();
  const block = changeBlock(status);
  useEffect(() => {
    client.policy().then(setState, e => setFailure(errorMessage(e)));
    client.plugins().then(setPlugins, () => setPlugins(null));
  }, [client]);
  async function run<T>(action: () => Promise<T>, apply: (value: T) => void, done: string) {
    setBusy(true); setFailure(""); setMessage("");
    try { apply(await action()); setMessage(done); }
    catch (e) {
      const code = typeof e === "object" && e && "code" in e ? (e as { code: string }).code : "";
      setFailure(code === "denied" ? "Set a PIN first (Settings → PIN). Safety changes always need it." : errorMessage(e));
    } finally { setBusy(false); }
  }
  if (!state) return failure ? <p className="form-error" role="alert">{failure}</p> : <p className="muted">Loading the safety policy…</p>;
  const groups = groupEntries(state.entries);
  const owned = plugins?.plugins ?? [];
  return <div className="safety-settings">
    <p className="muted">These rules limit what plugins and commands may do. Strict is today's behaviour. Keys, passwords and raw sessions are never available to a plugin, and no setting here changes that.</p>
    {block && <p className="form-error" data-blocked>{block}</p>}
    {failure && <p className="form-error" role="alert">{failure}</p>}{message && <p data-safety-message>{message}</p>}

    <fieldset className="profile-choice" disabled={busy || Boolean(block)}><legend>Profile</legend>
      {PROFILES.map(name => <label key={name}><input type="radio" name="safety-profile" checked={state.profile === name} onChange={() => void run(() => client.setPolicyProfile(name), setState, `${PROFILE_TEXT[name].title} profile in force.`)} /><span><strong>{PROFILE_TEXT[name].title}</strong><small>{PROFILE_TEXT[name].detail}</small></span></label>)}
    </fieldset>
    <p className="muted" aria-label="Profile status">{state.matches_profile ? `Matches the ${profileTitle(state.matches_profile)} profile exactly.` : `Started from ${profileTitle(state.profile)}; some values were changed by hand.`} {loosenedNote(state.loosened_count)}</p>

    <h4>Plugin safety levels</h4>
    {owned.length === 0 ? <p className="muted">No plugins found.</p> : <ul className="level-list" aria-label="Plugin safety levels">{owned.map(plugin => <li key={plugin.id}><span><strong>{plugin.name}</strong>{plugin.safety_effects.length > 0 && <small>{plugin.safety_effects.join(" · ")}</small>}</span>
      <select aria-label={`Safety level for ${plugin.name}`} disabled={busy || Boolean(block)} value={plugin.safety_level} onChange={e => void run(() => client.setPluginLevel(plugin.id, e.target.value), setPlugins, `${plugin.name} is now ${e.target.value}.`)}>
        {(["sandboxed", "trusted", "owner"] as const).map(level => <option key={level} value={level}>{LEVEL_TEXT[level]}</option>)}
      </select></li>)}</ul>}

    <h4>Every setting</h4>
    {groups.map(group => <section key={group.group} className="safety-group" aria-label={group.group}><h5>{group.group}</h5><p className="muted">{group.protects}</p>
      <table><thead><tr><th>Setting</th><th>Default</th><th>Now</th><th></th></tr></thead><tbody>{group.entries.map(entry => { const mark = entryMark(entry); const text = edit[entry.setting] ?? entry.current;
        return <tr key={entry.setting} data-loosened={entry.loosened || undefined}><td><code>{entry.setting}</code></td><td>{entry.default}</td>
          <td><input aria-label={`${entry.setting} value`} value={text} disabled={busy || Boolean(block)} onChange={e => setEdit({ ...edit, [entry.setting]: e.target.value })} />
            <button disabled={busy || Boolean(block) || text === entry.current} aria-label={`Save ${entry.setting}`} onClick={() => { const json = valueJson(entry, text); if (json === null) { setFailure(`“${text}” does not fit ${entry.setting}.`); return; } void run(() => client.setPolicyValue(entry.setting, json), value => { setState(value); setEdit({}); }, `${entry.setting} saved.`); }}>Save</button></td>
          <td>{mark && <span className="safety-mark">{mark}</span>}</td></tr>; })}</tbody></table></section>)}

    <details className="plugin-more"><summary>Raw policy</summary><pre aria-label="Raw policy">{state.raw}</pre></details>
  </div>;
}
