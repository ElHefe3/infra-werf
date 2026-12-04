# F28 — Headless server design

<!-- atlas-feature: {"id":"F28","scope":"S15","depends_on":["F12"],"deferred":false} -->

## Work packet

**Outcome:** The headless server for shared workspaces has a written threat model and a certificate plan that the owner has accepted, so no server code starts on an unexamined design.

**User journey:** The owner reads the threat model → sees what the server would expose, who can do what, and what a breach would allow → accepts it or asks for changes → reads the certificate plan for signing people in.

**Scope:** [S15](../scopes/S15-server-design.md). **Feature prerequisites:** [F12](F12-release-acceptance.md).

Read [SCOPE.md](../SCOPE.md) for access boundaries; use [AGENT.md](../AGENT.md) for execution/proof rules. Ticket dependencies, not numeric ordering, control implementation.

Context: [D070](../discovery/D070-owner-adopts-pillars.md) chose a headless server as the shared store, gRPC with mutual TLS as the transport, and local accounts plus OIDC for identity. It also requires a written threat model before any ticket for the server is activated.

## T068 — Write the server threat model

<!-- atlas-ticket: {"id":"T068","feature":"F28","status":"done","depends_on":[],"evidence":"../evidence/T068-acceptance.md"} -->

**Pillars:** P7, P4, P2

### Outcome and included work

A threat model for the headless server in `agent/SERVER-THREAT-MODEL.md`, and a decision record for what it implies. It names what the server holds, who can reach it, what each kind of person can do, and what a breach would allow.

### Exclusions

Any server code; choosing a vendor or hosting platform; changing what the desktop app does today.

### Implementation and contracts

Cover at least:

- **Assets:** shared settings, the map and server list, plugin definitions, the activity log, user accounts and each person's PIN hash. State which of these may be on the server and which may not.
- **Never on the server:** SSH private keys, sudo passwords, protected file contents and raw sessions. Say how the app still reaches a machine without the server holding a way in (the SSH identity stays on each person's PC, per [SCOPE.md](../SCOPE.md) rule 3).
- **Actors and boundaries:** the owner, a person with a role, a plugin, another process on the server host, an attacker on the network, and an attacker with a stolen client certificate.
- **Breach cases:** what is lost if the server database is read, if it is altered, and if the server host is taken over. The shared policy ([T072](F29-safety-policy.md)) can be loosened by the owner only, so state how the server enforces that.
- **Audit:** what is recorded, who can read it, and how tampering shows.
- **Availability:** what each client can still do when the server is down, matching the local-first decision in D070.

Write the decisions as a discovery note linked from the document.

**Ticket dependencies:** none.

### Acceptance criteria

- [x] The threat model covers the assets, never-on-server list, actors, breach cases, audit and availability above.
- [x] Each risk names its mitigation or states it is accepted, with the reason.
- [x] A discovery note records the resulting decisions and is linked from the model.
- [x] The owner has read and accepted it, or listed the changes they want.

### Verification

Tracker and link check; review against the pillars; owner reading.

### Evidence and closure

Accepted by the owner on 2026-12-02: [T068 acceptance](../evidence/T068-acceptance.md), [SERVER-THREAT-MODEL.md](../SERVER-THREAT-MODEL.md) and [D071](../discovery/D071-server-design-decisions.md). All eight proposed decisions were accepted unchanged.

### Stop conditions

Stop if the design needs a private key or sudo password to reach the server; that contradicts SCOPE.md rule 3 and 4 and needs the owner's decision.

## T069 — Plan the certificate lifecycle

<!-- atlas-ticket: {"id":"T069","feature":"F28","status":"done","depends_on":["T068"],"evidence":"../evidence/T069-acceptance.md"} -->

**Pillars:** P7, P4

### Outcome and included work

A plan, recorded as a discovery note, for the private certificate authority that gRPC with mutual TLS needs: who issues client certificates, how a new person joins, how they rotate, and how one is revoked.

### Exclusions

Creating a real authority or certificate; the OIDC provider choice; a browser or phone gateway.

### Implementation and contracts

Decide and record: where the authority's key lives and who can use it; certificate lifetime and rotation; how enrolment works for a person who has no certificate yet (including a single-use, short-lived code approved by the owner); how revocation reaches a running server; what happens if the authority's key is lost; and how OIDC sign-in is bound to a certificate rather than replacing it.

**Ticket dependencies:** [T068](#t068--write-the-server-threat-model).

### Acceptance criteria

- [x] Issue, join, rotate and revoke are each described step by step with who performs them.
- [x] The loss or theft of the authority key and of a client key each have a stated recovery.
- [x] The plan uses no unauthenticated listener and no TLS-validation bypass.
- [x] The owner has accepted the plan.

### Verification

Tracker and link check; review against the threat model; owner reading.

### Evidence and closure

Accepted by the owner on 2026-12-02: [T069 acceptance](../evidence/T069-acceptance.md) and [D072](../discovery/D072-certificate-plan.md).

### Stop conditions

Stop if the plan needs a key to be copied to a server the owner does not control.
