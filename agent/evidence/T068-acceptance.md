# T068 acceptance — headless server threat model

Date: 2026-12-02. Feature: F28 / S15. Ticket: T068.
Revision: d7d15a7
Result: pass

Branch `docs/pillars`. Documentation only; no code, listener, certificate or server was created, and nothing was pushed.

## What was accepted

The owner read [SERVER-THREAT-MODEL.md](../SERVER-THREAT-MODEL.md) and accepted all eight decisions in [D071](../discovery/D071-server-design-decisions.md) without changes on 2026-12-02:

1. The server never holds credentials.
2. Policy, trust levels and plugin bundles are signed by the owner.
3. The PIN stays on each PC.
4. Members see only the machine groups granted to them.
5. Client certificates are short-lived and checked against a revocation list.
6. The activity log is append-only and hash-chained.
7. No unauthenticated listener; mutual TLS before any request is parsed.
8. The server runs unprivileged.

The owner also accepted the correction to [D070](../discovery/D070-owner-adopts-pillars.md): server-run jobs are not supported by this design.

## Criteria

- The model covers assets, the never-on-server list, actors, breach cases, audit and availability.
- Each risk names a mitigation or is listed as accepted with its reason (sections 5 and 7).
- D071 records the decisions and is linked from the model.
- The owner accepted the model.

## Checks

`python agent/check_tracker.py --self-test` passes: 74 tickets, 18 rejection fixtures and 2 positive fixtures.
