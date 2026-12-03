# Shared-setting sync contract

Status: **draft for owner review** (T074). No server exists. This contract is what the desktop app speaks to a future server, and what the stand-in server in `crates/atlas-core/src/sync.rs` speaks in tests. It follows [D071](discovery/D071-server-design-decisions.md) and [D072](discovery/D072-certificate-plan.md): gRPC with mutual TLS, the server wins on shared settings, the local workspace stays usable offline.

## What is shared

Only the **workspace layer** of the layered settings ([T073](features/F30-layered-settings.md)): a setting's key, its value and whether it is locked. The person layer stays on the person's PC. Policy, trust levels and plugin bundles are owner-signed documents with their own message kinds, added when the server scope is written; they are not carried by this queue.

## What is never sent

Keys, passwords, PINs or PIN hashes, protected data, raw sessions, and anything else the [threat model](SERVER-THREAT-MODEL.md) keeps off the server. A change carries only the fields below. If a future change needs more, stop and record a discovery (T074 stop condition).

## Messages

**Change** (client to server), one per queued change, in order:

| Field | Meaning |
| --- | --- |
| `id` | Unique ID, so a retry is not applied twice |
| `key` | Setting key |
| `value` | Boolean, integer or text, matching the setting's type; absent when the workspace value was removed |
| `locked` | Whether the workspace locks the setting |
| `actor` | Who made the change (P7); never empty |
| `made_at` | When it was made locally |
| `base_revision` | The server revision of this key the change was made on top of, as last told to this PC by an `accepted` or `conflict` reply; absent if this PC never saw the server's value |

**Reply** (server to client), exactly one per change:

| Reply | Meaning | Client does |
| --- | --- | --- |
| `accepted(revision)` | The server stored it | Marks the change shared |
| `rejected(reason)` | The server refuses it (for example the actor's role) | Keeps the local value, marks the change rejected, and shows the workspace as out of sync until the owner dismisses it |
| `conflict(value, locked, revision)` | The server holds the key at a revision other than the change's `base_revision` (someone else changed it since) | **The server wins**: the local value is replaced with the server's, and the change is shown as replaced |
| no reply | The server cannot be reached | The change stays queued and shows "not yet shared" |

A change with an `id` the server already applied gets the same reply again.

## Queue rules

1. Every change to a workspace setting is queued in the same step that stores it. With no server, or while offline, nothing is lost.
2. Changes are sent in the order they were made, one at a time; a failure to reach the server stops the pass and leaves the rest queued.
3. A queued change stays until the server answers. It is not dropped because time has passed.
4. Answers are kept for display until the owner dismisses them.
5. The client remembers, per key, the last revision the server told it. A new change records it as `base_revision`.
6. When a change is accepted, this PC's later queued changes to the same key are rebased onto the accepted revision, since they were made on top of it. After a conflict they keep their old base: they were made before this PC saw the server's value, so the server wins over them too.

## States the interface shows (P1)

| State | When |
| --- | --- |
| Local only | No server attached and nothing queued |
| Not yet shared | Changes are queued and no answer has arrived (no server, or not tried yet) |
| Offline | A server is attached and the last attempt could not reach it |
| Out of sync | A change was rejected or replaced and has not been dismissed |
| Shared | A server is attached and nothing is queued or unresolved |

Out of sync outranks offline, offline outranks not yet shared.

## Open for the server scope

- **Dismissed history.** How long answered changes are kept is a setting to define.

## Transport

gRPC over mutual TLS with the certificates of [D072](discovery/D072-certificate-plan.md). The client verifies the server against the pinned root; there is no way to skip verification. The queue and its states do not depend on the transport, so the stand-in server and the real one answer the same questions.
