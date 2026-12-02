# F31 — Safety settings page

<!-- atlas-feature: {"id":"F31","scope":"S17","depends_on":["F29","F27"],"deferred":false} -->

## Work packet

**Outcome:** The owner sees every safety setting in one place, picks a profile, and changes policy only with the PIN.

**User journey:** Open Settings → Safety → see every rule with its default and what it protects → pick a profile or change one value after entering the PIN → see the loosened rules marked on the plugin or screen they affect → find each change in the activity log.

**Scope:** [S17](../scopes/S17-safety-settings-page.md). **Feature prerequisites:** [F29](F29-safety-policy.md), [F27](F27-interface-look.md) (the owner PIN, T065).

Read [SCOPE.md](../SCOPE.md) for access boundaries; use [AGENT.md](../AGENT.md) for execution/proof rules. Ticket dependencies, not numeric ordering, control implementation.

Context: [D070](../discovery/D070-owner-adopts-pillars.md) records that only the owner may change policy, with the PIN. The page is split from the policy work so that the policy object and trust levels do not wait for the S14 gate; this page does, because it needs the PIN (T065). Activated by the owner on 2026-12-02.

## T072 — Profiles and the Safety settings page

<!-- atlas-ticket: {"id":"T072","feature":"F31","status":"todo","depends_on":["T071","T065"],"evidence":null} -->

**Pillars:** P2, P4, P5, P6

### Outcome and included work

Three profiles (*strict*, *balanced*, *open*) and a Settings → Safety page. Strict is the default and today's behaviour. The page lists each setting, its default and its current value, and marks anything loosened. Only the owner, with the PIN, can change it.

### Exclusions

Per-person policy (that is [F30](F30-layered-settings.md)); synchronising policy to a server.

### Implementation and contracts

A profile is a named set of values over the policy. Any single value may differ from its profile and the page shows it as "changed from profile". Loosened settings also show as a badge on the plugin page or screen they affect. A change writes an activity-log entry naming who changed what from what to what. The page shows the simple profile first, then the per-setting list, then raw values (P5). A plugin has no way to call the policy-changing commands.

**Ticket dependencies:** [T071](F29-safety-policy.md#t071--trust-levels-per-plugin), [T065](F27-interface-look.md).

### Acceptance criteria

- [ ] A fresh install is on strict and every existing check passes.
- [ ] Switching to balanced or open changes exactly the values each profile lists, and the page shows them.
- [ ] Changing policy needs the PIN; with no PIN set, a change asks the owner to set one first.
- [ ] Every loosened setting shows where it applies and is in the activity log.
- [ ] The hostile-view suite passes under strict and under open.

### Verification

Rust tests; UI model tests; the hostile-view suite in both profiles; a native journey on the installed build.

### Evidence and closure

Code ahead of the gate, 2026-12-02 (status stays todo until T071 and T065 are done): `crates/atlas-core/src/profiles.rs` defines the three profiles and `Policy::loosened()`, which names every setting that differs from strict, with `tests/profiles.rs` (5 tests). The balanced and open values are proposals for the owner to accept. Not done: the Settings → Safety page, the PIN gate on changes, marks on the plugin or screen a loosened rule affects, the activity-log entry for each change, and the native journey.

### Stop conditions

Stop if the page would let a plugin's code reach the policy-changing commands.
