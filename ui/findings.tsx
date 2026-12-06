import React, { useCallback, useEffect, useState } from "react";
import type { FindingsState, JobFindingsView } from "./contracts.gen";
import { createWorkspaceClient } from "./workspace-client";
import { errorMessage } from "./map-model";
import { date } from "./workspace-parts";
const client = createWorkspaceClient();

/** A finding count in words. */
export const attentionLabel = (count: number) => `${count} ${count === 1 ? "needs" : "need"} attention`;

const RUN: Record<JobFindingsView["state"], string> = { done: "Finished", failed: "Failed", cancelled: "Cancelled", running: "Running" };

function Entry({ entry, open }: { entry: JobFindingsView; open: (serverId: string) => void }) {
  const found = entry.findings.length;
  return <article className={`finding-entry ${found ? "attention" : entry.state}`} aria-label={`${entry.title} on ${entry.server_name}`}>
    <header><strong>{entry.server_name}</strong><span className="kind">{entry.title} · {entry.plugin_name}</span>
      <button className="text-button" aria-label={`Open ${entry.server_name} plugin data`} onClick={() => open(entry.server_id)}>Open</button></header>
    <p className={`pack-value ${found ? "unhealthy" : entry.state === "done" ? "healthy" : "unknown"}`}>{found ? attentionLabel(found) : entry.state === "done" ? "Nothing needs attention" : RUN[entry.state]}</p>
    {entry.summary && <p className="finding-summary" aria-label={`${entry.title} summary on ${entry.server_name}`}>{entry.summary}</p>}
    {found > 0 && <ul className="finding-reasons" aria-label={`${entry.title} findings on ${entry.server_name}`}>{entry.findings.map((finding, index) => <li key={index}>{finding.reason}</li>)}</ul>}
    <small>{entry.stale && <strong className="stale-tag">Stale: older than its schedule allows · </strong>}Last run ended <time dateTime={entry.finished_at}>{date(entry.finished_at)}</time>{entry.attended ? ", started by you" : ", by its schedule"}</small>
  </article>;
}

/** T057: what plugin jobs found, across every server where the owner allows them. */
export function FindingsOverview({ open }: { open: (serverId: string) => void }) {
  const [state, setState] = useState<FindingsState | null>(null);
  const [failure, setFailure] = useState("");
  const load = useCallback(() => { client.jobFindings().then(value => { setState(value); setFailure(""); }, error => setFailure(errorMessage(error))); }, []);
  useEffect(() => { load(); const timer = window.setInterval(load, 4000); return () => window.clearInterval(timer); }, [load]);
  const attention = state?.entries.filter(entry => entry.findings.length > 0) ?? [];
  const rest = state?.entries.filter(entry => entry.findings.length === 0) ?? [];
  return <section className="findings-view" aria-label="Findings">
    <h2>Findings</h2>
    <p>What plugin jobs found on your servers in their latest run. Only servers where you allow the job right now are listed. Runs are kept in memory while InfraWerf is open; nothing here contacts a server.</p>
    {failure && <p className="form-error" role="alert">{failure}</p>}
    {state && !state.entries.length && <p className="empty-copy">No plugin job has run yet. Run one from a server’s Plugin data tab, or give it a schedule on the plugin’s page.</p>}
    {attention.length > 0 && <section aria-label="Needs attention"><h3>Needs attention</h3>{attention.map(entry => <Entry key={`${entry.server_id}.${entry.plugin_id}.${entry.contribution_id}`} entry={entry} open={open} />)}</section>}
    {rest.length > 0 && <section aria-label="Nothing to report"><h3>{attention.length ? "Everything else" : "Nothing needs attention"}</h3>{rest.map(entry => <Entry key={`${entry.server_id}.${entry.plugin_id}.${entry.contribution_id}`} entry={entry} open={open} />)}</section>}
  </section>;
}
