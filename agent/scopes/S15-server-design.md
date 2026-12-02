# S15 — Shared server design

<!-- atlas-scope: {"id":"S15","features":["F28"],"depends_on":["S12"],"window":2,"deferred":false,"evidence":"../evidence/S15-acceptance.md"} -->

## Outcome

The design for a shared headless server is written down and reviewed by the owner before any server code exists: a threat model and a certificate plan.

## Entry and sequence

The owner decided the direction on 2026-12-02 ([D070](../discovery/D070-owner-adopts-pillars.md)) and the [pillars](../PILLARS.md) govern every ticket here. It narrowly widens the [SCOPE.md](../SCOPE.md) exclusions on multi-user roles and on plugin limits; see the stop boundary below.

This scope is documentation and decision work and changes no behaviour. The policy and settings work that follows from the same decision is [S16](S16-safety-policy-and-layered-settings.md), which stays deferred until the owner activates it.

**Scope dependencies:** [S12](S12-extensibility.md). **Budget:** owner-authorised extension; no fixed window.

## Feature batches

| Feature | Tickets | Journey |
| --- | --- | --- |
| [F28](../features/F28-server-design.md) | T068–T069 | The owner reads a threat model and a certificate plan for the headless server and accepts or changes them before any server code is written. |

Ticket status is canonical in the feature packets; scope progress is derived.

## Acceptance gate

- [x] The owner has accepted the server threat model.
- [x] The owner has accepted the certificate plan.
- [x] No behaviour, data or access boundary changed.

## Verification and refinement

Tracker and link check, review against the pillars, and the owner reading the documents.

## Exclusions and stop boundary

- No server, identity provider, certificate authority or network listener is built or created.
- Nothing here lets a key, password or raw session leave a person's PC. [SCOPE.md](../SCOPE.md) rules 1–8 are unchanged.
- Stop if a pillar cannot be met; raise it under [Changing a pillar](../PILLARS.md#changing-a-pillar) first.

## Exit

Owner acceptance of the threat model and the certificate plan.
