# T069 acceptance — certificate lifecycle plan

Date: 2026-12-02. Feature: F28 / S15. Ticket: T069.
Revision: dc4c5d6
Result: pass

Branch `docs/pillars`. Documentation only; no authority, certificate, key or listener was created, and nothing was pushed.

## What was accepted

The owner read [D072](../discovery/D072-certificate-plan.md) and accepted it on 2026-12-02 without changes, including the default lifetimes (root 10 years, issuing CA 1 year, owner signing key certificate 2 years, server 30 days, client 7 days) and OIDC re-verification as a setting.

- Three keys with separate jobs: an offline root, an issuing CA on the server, and the owner signing key on the owner's PC.
- Issue, join, rotate and revoke, each step by step with who performs it.
- A stated recovery for every lost or stolen key and for a wrong clock.
- No unauthenticated listener, no verification bypass and no trust on first use.

## Criteria

- Issue, join, rotate and revoke are described step by step with who performs them.
- The loss or theft of the authority key and of a client key each have a stated recovery.
- The plan uses no unauthenticated listener and no TLS-validation bypass.
- The owner accepted the plan.

## Checks

`python agent/check_tracker.py --self-test` passes.
