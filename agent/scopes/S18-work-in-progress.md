# S18 — Work in progress and closing while busy

<!-- atlas-scope: {"id":"S18","features":["F32"],"depends_on":["S14"],"window":2,"deferred":false,"evidence":"../evidence/S18-acceptance.md"} -->

## Outcome

InfraWerf shows, quietly, when it is working, and closing it while it works offers clear choices instead of an error.

## Entry and sequence

Requested by the owner on 2026-12-03 and activated the same day. It builds on the S14 interface.

**Scope dependencies:** [S14](S14-interface-look.md). **Budget:** owner-authorised extension; no fixed window.

## Feature batches

| Feature | Tickets | Journey |
| --- | --- | --- |
| [F32](../features/F32-work-in-progress.md) | T075 | See the working mark, close while a check runs, and choose to keep open, close when finished, or stop and close. |

Ticket status is canonical in the feature packets; scope progress is derived.

## Acceptance gate

- [x] Running work is visible without drawing attention, and nothing runs that the indicator does not show.
- [x] Closing while busy never loses data: stopped work saves nothing partial, and finished work is kept.
- [x] The owner accepts the indicator and the close dialog on the installed build.

## Verification and refinement

Rust tests, UI model tests, one native journey and owner review on the installed build.

## Exclusions and stop boundary

- Nothing already done on a server is undone.
- Stop if a pillar cannot be met; raise it under [Changing a pillar](../PILLARS.md#changing-a-pillar) first.

## Exit

Owner acceptance on the installed build.
