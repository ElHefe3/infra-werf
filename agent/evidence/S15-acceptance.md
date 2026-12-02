# S15 acceptance — shared server design

Date: 2026-12-02. Scope: S15. Tickets: T068, T069.
Revision: dc4c5d6
Result: pass

Branch `docs/pillars`. Documentation and decisions only; nothing was built, created or pushed.

## Gate

- The owner accepted the [server threat model](../SERVER-THREAT-MODEL.md) and its eight decisions ([T068 acceptance](T068-acceptance.md), [D071](../discovery/D071-server-design-decisions.md)).
- The owner accepted the certificate plan ([T069 acceptance](T069-acceptance.md), [D072](../discovery/D072-certificate-plan.md)).
- No behaviour, data or access boundary changed: only documents, the tracker check and its tests were edited.

## What this unlocks

A server still needs its own scope. [S16](../scopes/S16-safety-policy-and-layered-settings.md) remains deferred until the owner activates it.
