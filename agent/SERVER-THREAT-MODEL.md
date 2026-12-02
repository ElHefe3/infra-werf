# Headless server threat model

Status: **draft for owner review** (T068). Nothing here is built. The decisions it proposes are listed in [D071](discovery/D071-server-design-decisions.md); the owner accepts or changes each one before the certificate plan (T069) or any server code starts.

Direction already decided in [D070](discovery/D070-owner-adopts-pillars.md): a headless server holds shared configuration; the desktop app talks to it over gRPC with mutual TLS; people sign in with local accounts or OIDC; the local workspace stays usable without the server. Pillars [P1, P2, P4, P6, P7](PILLARS.md) apply.

## 1. What the server is, and is not

The server is a **store and a referee for shared configuration**. It keeps what several people share and tells each client what it may see. It does not reach any machine, run any command, or hold any credential that does. Each person's PC keeps its own OpenSSH identity and reaches machines itself, exactly as today ([SCOPE.md](SCOPE.md) rules 3 and 4).

This one choice removes the worst breach: taking over the server does not give an attacker a way into the machines it describes.

## 2. Assets

| Asset | Stored on the server? | Why it matters |
| --- | --- | --- |
| Shared settings (workspace layer) | Yes | Changing them changes how everyone's app behaves. |
| **Policy** and plugin trust levels | Yes, **as owner-signed documents** | The safety rules. Forging one loosens everyone's protections. |
| Server list and map (hostnames, addresses, ports, roles, relationships) | Yes | A ready-made reconnaissance map of the whole estate. |
| Plugin definitions (manifests, packs, WebAssembly modules) | Yes, **as owner-signed bundles** | A malicious plugin would reach every person who enables it. |
| User accounts, roles, certificate records | Yes | Decide who may do what. |
| Activity log | Yes | The record of who changed what. |
| Per-person settings (person layer) | Optionally, owner of each person's data | Preferences; low value. |
| SSH private keys, passphrases, sudo passwords | **Never** | They open the machines. |
| Protected file contents, terminal output, raw sessions | **Never** | Fetched on demand on the person's PC only (rule 2). |
| PIN values and PIN hashes | **Never** | The PIN is a local protection for each PC ([D067](discovery/D067-owner-pin.md)). |
| Plugin or secret values from OpenBao | **Never** | Out of scope for the server. |

## 3. Who can touch it

| Actor | Can reach | Trusted to |
| --- | --- | --- |
| **Owner** | Everything, with a client certificate and the owner signing key | Change policy, plugins, roles, certificates. |
| **Member** | The API with a client certificate and a role | Read and change only what the role allows; machines limited to the groups they are granted. |
| **Plugin** | Nothing on the server | A plugin never calls the server; the app does, on the person's behalf. |
| **Another process on the server host** | Files and local ports | Nothing. Treated as hostile. |
| **Network attacker** | The server's private address if routable | Nothing. No unauthenticated listener exists. |
| **Holder of a stolen client certificate** | Whatever that person could | See [breach cases](#5-breach-cases). |
| **Server administrator** | The host and database files | Not trusted with policy or plugins (they are signed) but can read non-secret metadata. |
| **OIDC provider** | Sign-in assertions | Identifies a person; cannot create a certificate by itself. |

## 4. Design requirements

These are the proposals the owner accepts or changes (see D071).

1. **No unauthenticated surface.** The server listens only on a private interface (LAN or tailnet), never a public one. The TLS handshake requires a valid client certificate before any request is parsed. Health checks use the same certificate. There is no development bypass.
2. **Signed policy and plugins.** Policy, trust levels and plugin bundles carry the **owner's signature**. A client verifies the signature and refuses anything unsigned, altered or older than the version it already holds. The server stores and forwards them; it cannot create or change them. A client with no valid policy uses its last verified one, or strict.
3. **The PIN never leaves the PC.** Changing policy needs the owner's PIN at the owner's PC, which releases the signing key to sign the change. The server checks the signature and the owner role; it never sees a PIN. This is how "policy changes need the owner's PIN" ([D070](discovery/D070-owner-adopts-pillars.md)) survives a server in the middle.
4. **Roles and machine groups.** A member sees only the machines in groups granted to them. The map is confidential: the server returns a person's view, not the whole map.
5. **Short-lived client certificates** (days, not years), checked against a revocation list held by the server at every connection. Issue, rotate and revoke are planned in T069.
6. **Append-only, tamper-evident log.** Each entry names the actor, action, target, previous and new value, and a hash of the entry before it. The server signs the chain head. The owner's app keeps a copy of the latest head, so a rewritten history is detected.
7. **Bounded requests.** Maximum message size, per-client rate and per-client storage quotas; authentication happens before any request body is parsed.
8. **Least-privilege host.** The server runs as a dedicated unprivileged account (rootless container or service user), with its database and private keys readable only by that account. Backups are encrypted.
9. **No server-side execution against machines.** See [what this rules out](#7-what-this-rules-out-and-what-it-leaves-open).

## 5. Breach cases

| What happens | What the attacker gets | What they cannot do | Detected by |
| --- | --- | --- | --- |
| **Database is read** | The estate map and who has access; account and certificate records; the activity log | Reach any machine (no credentials stored); read any PIN; read protected data | Host and access monitoring on the server; not by the app |
| **Database is altered** | Nothing they can use against policy or plugins: those are signed. They can change the map, roles and settings the server controls | Loosen safety rules or push a plugin | Signature failure on the client; broken log hash chain; the owner's saved chain head |
| **Server host taken over** | Everything above, live, and the server's TLS key (impersonate the server to clients) | Forge policy or plugins; reach machines; unlock a PIN | Clients pin the server's certificate authority, so impersonation needs the authority key too; log chain |
| **Client certificate stolen** | That person's access and role for the certificate's life | Act as owner (needs the owner signing key, released by PIN); exceed their machine groups | Revocation on report; short lifetime; log of every action under that certificate |
| **Owner certificate stolen, no PIN** | Owner-role API access | Sign policy or plugins (key is released only by PIN) | Log; revoke and rotate |
| **Owner signing key and PIN stolen** | Full control of policy and plugins | Nothing is hidden from the log | Chain-head mismatch in the owner's other copies; this is the case the owner must prevent by protecting their PC |
| **Certificate authority key stolen** | Issue new client certificates | Sign policy or plugins; reach machines | New authority and re-enrolment (T069); log |
| **OIDC provider compromised** | A forged identity assertion | Obtain a certificate without the owner approving enrolment | Enrolment approval is separate from sign-in |
| **A member goes bad** | Their role's view and changes | See machine groups not granted; change policy | Log; revocation. Data already synced to their PC cannot be recalled |

## 6. Audit and availability

**Audit.** The server records every change to shared state and every certificate event. The owner can read all of it; a member can read entries about themselves. Entries are never edited or deleted; retention is a setting, and trimming old entries records a signed tombstone with the range removed.

**Availability.** The local workspace works with no server (D070). When the server is unreachable the app keeps the last verified shared settings and policy, queues shared changes as "not yet shared", and the map shows the workspace as offline (P1). Revocation cannot reach a PC while offline, but a revoked person cannot reach the server either; what they already hold on their own PC stays there. The server is not a single point of failure for managing machines, only for sharing changes.

## 7. What this rules out, and what it leaves open

- **Server-run jobs are ruled out.** The earlier [D070](discovery/D070-owner-adopts-pillars.md) noted that a server would give jobs a place to run with the app closed. That would need the server to hold a way into machines, which defeats section 1. If the owner wants unattended jobs later, it needs its own decision: a dedicated, low-privilege, allow-listed identity created for that purpose, with its own threat model.
- **A browser or phone client** cannot speak gRPC with mutual TLS directly; that needs a gateway, which would be a second surface to model. Not covered here.
- **Residual risks the model accepts:** an owner whose PC, signing key and PIN are all stolen; data already copied to a person's PC before revocation; reconnaissance value of the map to anyone who legitimately holds a role.

## 8. Mapping to the pillars

| Pillar | Where it shows up |
| --- | --- |
| P1 | Offline and out-of-sync states shown on the map; the server's trust state is visible, not assumed. |
| P2 | Strict is the fallback when no valid policy is held; every limit stays a setting. |
| P4 | Append-only signed log; every policy change names who and what. |
| P6 | Layers are resolved by the client from signed shared documents and the person's own settings. |
| P7 | Roles, machine groups, per-person certificates, actor on every action. |
