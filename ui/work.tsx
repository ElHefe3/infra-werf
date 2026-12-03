import React, { useEffect, useRef, useState } from "react";
import type { CloseMode, WorkState } from "./contracts.gen";
import { CLOSE_CHOICES, closeStage, indicatorVisible, isBusy, workIndicator, workLines } from "./work-model";

// Work in progress and closing while busy (T075).

/** A quiet mark in the top bar while InfraWerf works; hover for what runs. */
export function WorkIndicator({ work }: { work: WorkState | null }) {
  const busy = isBusy(work);
  const since = useRef<{ busy: number | null; idle: number | null }>({ busy: null, idle: null });
  const last = useRef<ReturnType<typeof workIndicator>>(null);
  const [, tick] = useState(0);
  if (busy && since.current.busy === null) since.current = { busy: Date.now(), idle: null };
  if (!busy && since.current.busy !== null) since.current = { busy: null, idle: Date.now() };
  const label = workIndicator(work);
  if (label) last.current = label;
  useEffect(() => { const timer = window.setInterval(() => tick(n => n + 1), 200); return () => window.clearInterval(timer); }, []);
  const visible = (work?.closing ?? "none") !== "none" || indicatorVisible(since.current.busy, since.current.idle, Date.now());
  if (!visible || !last.current) return null;
  return <span className="work-badge" title={last.current.detail} aria-label={last.current.detail} data-work-indicator><i aria-hidden="true" />{last.current.text}</span>;
}

/** Asked when the window is closed while work runs, and shown until it closes. */
export function CloseDialog({ work, choose, dismiss }: { work: WorkState; choose: (mode: CloseMode) => Promise<void>; dismiss: () => void }) {
  const ref = useRef<HTMLDialogElement>(null);
  const [sending, setSending] = useState(false);
  useEffect(() => { const dialog = ref.current!; dialog.showModal(); return () => dialog.close(); }, []);
  const stage = closeStage(work.closing);
  const lines = workLines(work.items);
  async function pick(mode: CloseMode) {
    setSending(true);
    try { await choose(mode); } finally { setSending(false); }
    if (mode === "none") dismiss();
  }
  return <dialog ref={ref} className="form-dialog close-dialog" aria-label={stage.title} onCancel={event => { event.preventDefault(); if (work.closing === "none") void pick("none"); }}>
    <div className="dialog-title"><div><p className="eyebrow">INFRAWERF WORKSPACE</p><h2>{stage.title}</h2></div></div>
    <p>{stage.lead}</p>
    {lines.length ? <ul className="close-work">{lines.map(line => <li key={line}>{line}</li>)}</ul> : <p className="muted">Nothing is running any more; closing now.</p>}
    {work.closing === "none" && <div className="close-choices">{CLOSE_CHOICES.map((choice, index) =>
      <button key={choice.mode} className={index === 0 ? "primary" : choice.mode === "stopping" ? "danger" : ""} autoFocus={index === 0} disabled={sending} onClick={() => void pick(choice.mode)}>
        <strong>{choice.label}</strong><span>{choice.detail}</span>
      </button>)}</div>}
    {work.closing === "when_finished" && <div className="close-choices"><button disabled={sending} onClick={() => void pick("none")}><strong>Don't close</strong><span>Keep InfraWerf open; background work starts again.</span></button></div>}
    {work.closing === "stopping" && <p className="muted">Stopping cannot be called back. Work stopped part-way is not saved.</p>}
  </dialog>;
}
