# D071 — Proposed decisions from the server threat model

Date: 2026-12-02. State: hypothesis (proposed; the owner has not yet accepted them). Affected tickets: T068, T069, T074. Related: [SERVER-THREAT-MODEL.md](../SERVER-THREAT-MODEL.md), [D070](D070-owner-adopts-pillars.md).

## Finding

Writing the threat model for the headless server produced eight design decisions and one correction to D070. They follow from one choice: the server stores and referees shared configuration and never holds a way into any machine.

## Proposed decisions

1. **The server never holds credentials.** No SSH keys, passphrases, sudo passwords, protected data, sessions, PINs or PIN hashes. Each PC reaches machines with its own OpenSSH identity.
2. **Policy, trust levels and plugin bundles are signed by the owner,** and clients verify the signature. The server is a store; it cannot change them. A client with no valid policy uses its last verified one, or strict.
3. **The PIN stays on each PC.** Changing policy needs the owner's PIN locally, which releases the signing key. The server checks the signature and the owner role.
4. **Members see only the machine groups granted to them.** The map is treated as confidential.
5. **Client certificates are short-lived** and checked against a revocation list at every connection.
6. **The activity log is append-only and hash-chained,** signed by the server, with the owner's app keeping a copy of the latest head.
7. **No unauthenticated listener,** private interface only, mutual TLS before any request is parsed, size and rate limits.
8. **The server runs unprivileged,** with its database and keys readable only by that account, and encrypted backups.

## Correction to D070

D070 said a headless server would give jobs a place to run with the app closed. That is **not** supported by this model, because it would need the server to hold a way into machines. Unattended jobs would need their own decision and threat model (a dedicated, low-privilege, allow-listed identity). D070 is corrected to match.

## Consequence

T069 (certificate plan) must provide: an authority the owner controls, short-lived client certificates, an owner signing key separate from the transport certificates, and revocation. T074 (sync contract) must carry signed documents and the actor on every change.

## Follow-up

The owner accepts, changes or rejects each decision above. The threat model is then final and T068 can close with evidence.
