# S17 — Safety settings page

<!-- atlas-scope: {"id":"S17","features":["F31"],"depends_on":["S12","S14","S16"],"window":2,"deferred":false,"evidence":"../evidence/S17-acceptance.md"} -->

## Outcome

The owner sees every safety setting in Settings → Safety, picks a profile, and changes policy only with the PIN.

## Entry and sequence

Split from [S16](S16-safety-policy-and-layered-settings.md) on 2026-12-02 and activated with it ([D070](../discovery/D070-owner-adopts-pillars.md)). It needs the owner PIN built in [S14](S14-interface-look.md) (T065), so it waits for that gate, and the policy and trust levels from S16.

**Scope dependencies:** [S12](S12-extensibility.md), [S14](S14-interface-look.md), [S16](S16-safety-policy-and-layered-settings.md). **Budget:** owner-authorised extension; no fixed window.

## Feature batches

| Feature | Tickets | Journey |
| --- | --- | --- |
| [F31](../features/F31-safety-settings-page.md) | T072 | The owner opens Settings → Safety, sees every rule with its default, picks a profile, changes a value with the PIN, and sees loosened rules marked where they apply. |

Ticket status is canonical in the feature packets; scope progress is derived.

## Acceptance gate

- [x] A fresh install is on strict and every existing check passes.
- [x] Changing policy needs the PIN, and a plugin cannot reach the policy-changing commands.
- [x] Every loosened setting shows where it applies and is in the activity log.
- [x] The owner accepts the Safety page on the installed build.

## Verification and refinement

Rust tests, UI model tests, the hostile-view suite under strict and open, and one native journey on the installed build.

## Exclusions and stop boundary

- [SCOPE.md](../SCOPE.md) rules 1–8 stay as the strict profile unless the owner has decided a rule can become a setting (T070). Nothing here lets a key, password or raw session reach a plugin or the frontend.
- Stop if a pillar cannot be met; raise it under [Changing a pillar](../PILLARS.md#changing-a-pillar) first.

## Exit

Owner acceptance of the Safety page on the installed build.
