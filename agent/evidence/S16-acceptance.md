# S16 acceptance — safety policy and layered settings

Date: 2026-12-03. Scope: S16. Features: F29, F30. Tickets: T070, T071, T073, T074.
Revision: fe29cbf
Result: pass

Branch `docs/pillars`; nothing pushed.

## Tickets

| Ticket | Evidence |
| --- | --- |
| T070 safety rule inventory and policy object | [T070-acceptance](T070-acceptance.md) |
| T071 trust levels per plugin | [T071-acceptance](T071-acceptance.md) |
| T073 layered settings store | [T073-acceptance](T073-acceptance.md) |
| T074 sync contract and "not yet shared" | [T074-acceptance](T074-acceptance.md) |

## Gate

| Gate item | Result |
| --- | --- |
| With the strict profile, every existing test and native suite behaves exactly as before. | Pass: T070 (all native suites on the release build), T072's runs under strict, and the full native suite (21 steps) on the 0.1.16 code, with two screenshot timeouts passing on rerun. |
| Every rule that can be loosened is listed with its default, and a plugin cannot change its own trust level. | Pass: the inventory [D073](../discovery/D073-safety-rule-inventory.md) (T070); trust levels change only through the PIN-gated main-window command (T071, T072). |
| Settings resolve through the three layers and the shared-but-not-yet-synced state is visible on the map. | Pass: T073 and T074. |
| The owner accepts the layered settings on the installed build. | Pass: the owner ticked every box of the [S16 owner checklist](S16-owner-checklist.md) on the installed 0.1.16 build, on their own workspace, backed up first. |
