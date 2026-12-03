# S16 — Safety policy and layered settings

<!-- atlas-scope: {"id":"S16","features":["F29","F30"],"depends_on":["S12","S15"],"window":2,"deferred":false,"evidence":"../evidence/S16-acceptance.md"} -->

## Outcome

InfraWerf's safety rules read from one owner-controlled policy with a strict default, and each plugin has a trust level. Settings come in layers (built-in, workspace, person), and a change to a shared setting that no server has accepted yet is shown honestly.

## Entry and sequence

The owner decided the direction on 2026-12-02 ([D070](../discovery/D070-owner-adopts-pillars.md)) and activated S16 the same day; the [pillars](../PILLARS.md) govern every ticket. It narrowly widens the [SCOPE.md](../SCOPE.md) exclusions on multi-user roles and on plugin limits, as set out below.

F29 (policy) and F30 (layered settings) are independent and can run in either order. F30's sync contract (T074) builds on the S15 certificate plan. The Safety settings page and its PIN gate are in [S17](S17-safety-settings-page.md), which waits for the owner PIN (T065, S14).

**Scope dependencies:** [S12](S12-extensibility.md), [S15](S15-server-design.md). **Budget:** owner-authorised extension; no fixed window.

## Feature batches

| Feature | Tickets | Journey |
| --- | --- | --- |
| [F29](../features/F29-safety-policy.md) | T070–T071 | The owner reads the inventory of every safety rule and marks each as a setting or fixed; the rules read from one policy that behaves exactly as today; a plugin gets a trust level that changes only the values its table lists. |
| [F30](../features/F30-layered-settings.md) | T073–T074 | A setting resolves from built-in default, workspace and person; a change to a shared setting shows as "not yet shared" until a server accepts it. |

Ticket status is canonical in the feature packets; scope progress is derived.

## Acceptance gate

- [x] With the strict profile, every existing test and native suite behaves exactly as before.
- [x] Every rule that can be loosened is listed with its default, and a plugin cannot change its own trust level.
- [x] Settings resolve through the three layers and the shared-but-not-yet-synced state is visible on the map.
- [x] The owner accepts the layered settings on the installed build.

## Verification and refinement

Rust tests per rule in strict and in a loosened setting, the existing hostile-view suite run under both, UI model tests and one native journey on the installed build.

## Exclusions and stop boundary

- No server is built here. A server needs its own scope after the owner accepts the S15 documents.
- [SCOPE.md](../SCOPE.md) rules 1–8 still apply as the strict profile. T070 lists each one and whether it can become a setting; each rule that does needs the owner's own decision, recorded in a discovery note, before it is loosened. Until then it stays fixed. In particular nothing here lets a key, password or raw session reach a plugin or the frontend.
- No identity provider, certificate authority or network listener is created.
- Stop if a pillar cannot be met; raise it under [Changing a pillar](../PILLARS.md#changing-a-pillar) first.

## Exit

Owner acceptance of the policy inventory and the layered settings on the installed build.
