# D072 — Certificate plan for the headless server

Date: 2026-12-02. State: resolved (accepted by the owner on 2026-12-02, unchanged; nothing is built or created). Affected tickets: T069, T074. Related: [SERVER-THREAT-MODEL.md](../SERVER-THREAT-MODEL.md), [D071](D071-server-design-decisions.md), [D070](D070-owner-adopts-pillars.md).

## Summary

gRPC with mutual TLS needs someone to issue certificates. This plan keeps three jobs on three separate keys so that no single stolen key lets an attacker both get in and rewrite the rules:

| Key | Lives | Does | Never does |
| --- | --- | --- | --- |
| **Root CA key** | Offline, owner custody, two copies on separate media | Signs the issuing CA, the owner signing key's certificate and rollover notices | Touches the server or any network |
| **Issuing CA key** | On the server host, own unprivileged process, encrypted at rest | Signs server and client certificates, only for identities the owner approved | Signs policy, plugins, enrolments or revocations |
| **Owner signing key** | On the owner's PC, released by the PIN (D071 decision 3) | Signs policy, plugin bundles, enrolment approvals and revocations | Authenticates a connection |

Clients **pin the root**, so a different server or a swapped issuing CA is refused unless the root signed it. There is no "skip verification" mode.

## Lifetimes (each is a setting, P2)

| Certificate | Default life | Renewal |
| --- | --- | --- |
| Root CA | 10 years | Owner, offline, with notice to all clients |
| Issuing CA | 1 year | Owner, offline root signs a new one |
| Owner signing key certificate | 2 years | Owner, signed by the root |
| Server certificate | 30 days | Automatic, by the issuing CA |
| Client certificate | 7 days | Automatic at half-life while the identity is approved and not revoked |

Keys use ECDSA P-256 for TLS and Ed25519 for signed documents. The server scope may change the algorithm after checking library support; the key roles do not change.

## The four operations

### Issue the authority (once, by the owner)

1. The owner's app creates the root key and certificate on the owner's PC.
2. The owner exports the root key to two separate offline media, encrypted, then removes it from the PC.
3. The root signs the owner signing key's certificate and the first issuing CA, which is installed on the server host.
4. The owner records the root fingerprint. Every invite carries it.

### Join (a new person)

1. **Owner:** creates an invite for a name and a role. It is single-use, expires in 15 minutes, carries the server address and the root fingerprint, and is signed with the owner signing key. For OIDC, the invite names the identity provider; for a local account it names the account.
2. **Person:** their app generates a private key on their PC, in the operating system's protected store and not exported, and sends only a certificate request with the invite code over TLS. The server is trusted only if it chains to the fingerprint in the invite.
3. **Person (OIDC only):** signs in with the provider. The provider's issuer and subject are bound to the request.
4. **Owner:** sees "pending" with the name, role and where the request came from, and approves it with the PIN. The approval is signed with the owner signing key.
5. **Server:** checks the approval signature and issues a client certificate carrying the person's ID and role as a URI name.
6. **Person:** sets their own PIN. The server never sees it.

An unapproved request is never issued a certificate, and expires after 15 minutes.

### Rotate

- **Client and server certificates** renew automatically: the client asks at half-life, proving possession of its current certificate. The server renews only if the identity is still approved and not revoked.
- **OIDC identities** are re-verified at a set interval (default 30 days); a person who fails it stops renewing and drops out within one certificate life.
- **Issuing CA:** the owner brings the root online, signs a new issuing CA, installs it on the server, and publishes a root-signed notice. Clients accept it because it chains to the root they pin.
- **Owner signing key:** the owner generates a new key, the root signs its certificate, and a root-signed notice replaces the old one.

### Revoke

1. **Owner:** picks a person or one certificate and revokes it with the PIN. The revocation is signed with the owner signing key.
2. **Server:** checks the signature, adds the identity to the revocation list, closes that person's open connections at once, and refuses new ones.
3. **Everyone else's app:** shows the revocation in the activity log.

A revoked certificate also stops working within one certificate life (7 days) even if the server missed the notice. Data already on the revoked person's PC cannot be recalled (threat model, section 5).

## Loss and theft

| What | Effect | Recovery |
| --- | --- | --- |
| **Client key or PC lost or stolen** | That person's access for up to 7 days | Owner revokes the identity and sends a new invite. No server data is lost. |
| **Owner PC lost, PIN not known** | The signing key stays sealed behind the PIN | Owner revokes the old owner signing key with the root, creates a new one, restores the PC's role. |
| **Owner signing key and PIN stolen** | Attacker can sign policy and plugins | Owner uses the root to revoke that key and certify a new one; clients refuse anything signed by the old key after the root-signed notice. This is the case the owner prevents by protecting their PC. |
| **Issuing CA key stolen** (server taken over) | Attacker can mint transport certificates for approved identities; cannot sign policy or plugins | Owner retires the issuing CA with the root, brings up a new server and CA, and re-invites people. Revoked and never-approved identities cannot be forged because the server checks the owner's signed approvals. |
| **Root key lost, copy remains** | Nothing | Use the other copy. |
| **Root key lost, no copy** | No way to rotate or recover the authority | Start a new root; every person is re-invited and re-pins. Server data survives because it is in the database, not in the certificates. |
| **Root key stolen** | Attacker can mint authorities | New root, out-of-band notice to everyone, re-invite. Treated as a full rebuild. |
| **Clock wrong on a PC** | Certificates look expired or not yet valid | The app shows a clear "clock" state on the map (P1). A five-minute tolerance applies. |

## What it never does

- **No unauthenticated listener and no verification bypass.** A client that cannot validate the server stops and says why.
- **No trust on first use.** The root fingerprint comes in the invite, from the owner.
- **No key leaves its machine.** The root stays offline, the client key stays on the person's PC, the owner signing key stays on the owner's PC, and the issuing CA key stays on the server.
- **OIDC never issues a certificate by itself.** Only an owner-signed approval does.

## Consequences for later tickets

- The server scope needs a small enrolment and renewal service and a revocation list that is checked on every connection and every long-lived stream.
- [T074](../features/F30-layered-settings.md) must treat "certificate expiring", "revoked" and "clock wrong" as visible states, not silent failures.
- A single-owner install has no authority, no invites and no server until the owner chooses to add one (P2).

## Left to the server scope

Library choices for the certificate and TLS code, and the final algorithm check. The lifetimes and OIDC re-verification are accepted as defaults and remain settings.
