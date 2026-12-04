# S18 acceptance — work in progress and closing while busy

Date: 2026-12-04. Scope: S18. Feature: F32. Ticket: T075.
Revision: 6fae567
Result: pass

Branch `docs/pillars`; nothing pushed.

| Ticket | Evidence |
| --- | --- |
| T075 work in progress and closing while busy | [T075-acceptance](T075-acceptance.md) |

## Gate

| Gate item | Result |
| --- | --- |
| Running work is visible without drawing attention, and nothing runs that the indicator does not show. | Pass: every workspace operation is admitted under a kind and counted in the register the indicator reads; steps inside a check count as that check. Owner confirmed the mark is quiet. |
| Closing while busy never loses data: stopped work saves nothing partial, and finished work is kept. | Pass: a stopped live check saves no observation; the SSH journey's stop-and-close leaves the database unchanged; work allowed to finish is saved before Close when finished closes. |
| The owner accepts the indicator and the close dialog on the installed build. | Pass: the owner ticked every box of the [S18 owner checklist](S18-owner-checklist.md) on the installed 0.1.18 build. |
