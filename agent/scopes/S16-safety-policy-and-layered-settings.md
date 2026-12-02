# S16 — Safety policy and layered settings

<!-- atlas-scope: {"id":"S16","features":["F29","F30"],"depends_on":["S12","S14","S15"],"window":null,"deferred":true} -->

## Outcome

InfraWerf's safety rules become owner-controlled policy with sensible defaults, grouped into profiles and per-plugin trust levels. Settings come in layers (built-in, workspace, person), and a change to a shared setting that no server has accepted yet is shown honestly.

## Entry and sequence

The owner decided the direction on 2026-12-02 ([D070](../discovery/D070-owner-adopts-pillars.md)); the [pillars](../PILLARS.md) govern every ticket. The owner activates S16 separately. It narrowly widens the [SCOPE.md](../SCOPE.md) exclusions on multi-user roles and on plugin limits, as set out below.

F29 (policy) can start as soon as the scope is activated. F30 (layered settings) needs the F28 documents from [S15](S15-server-design.md) first, because they shape its sync contract.

**Scope dependencies:** [S12](S12-extensibility.md), [S14](S14-interface-look.md) (the owner PIN), [S15](S15-server-design.md). **Budget:** deferred; outside the core target.

## Feature batches

| Feature | Tickets | Journey |
| --- | --- | --- |
| [F29](../features/F29-safety-policy.md) | T070–T072 | The owner opens Settings → Safety, sees every safety rule with its default, picks a profile, sets a plugin's trust level with the PIN, and sees loosened rules marked where they apply. |
| [F30](../features/F30-layered-settings.md) | T073–T074 | A setting resolves from built-in default, workspace and person; a change to a shared setting shows as "not yet shared" until a server accepts it. |

Ticket status is canonical in the feature packets; scope progress is derived.

## Acceptance gate

- [ ] With the strict profile, every existing test and native suite behaves exactly as before.
- [ ] Every rule that can be loosened is listed with its default, and a plugin cannot change policy.
- [ ] Settings resolve through the three layers and the shared-but-not-yet-synced state is visible on the map.
- [ ] The owner accepts the Safety page and the layered settings on the installed build.

## Verification and refinement

Rust tests per rule in strict and in a loosened setting, the existing hostile-view suite run under both, UI model tests and one native journey on the installed build.

## Exclusions and stop boundary

- No server is built here. A server needs its own scope after the owner accepts the S15 documents.
- [SCOPE.md](../SCOPE.md) rules 1–8 still apply as the strict profile. T070 lists each one and whether it can become a setting; each rule that does needs the owner's own decision, recorded in a discovery note, before it is loosened. Until then it stays fixed. In particular nothing here lets a key, password or raw session reach a plugin or the frontend.
- No identity provider, certificate authority or network listener is created.
- Stop if a pillar cannot be met; raise it under [Changing a pillar](../PILLARS.md#changing-a-pillar) first.

## Exit

Owner acceptance of the policy and settings journeys on the installed build.
