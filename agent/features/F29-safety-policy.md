# F29 — Safety as owner-controlled policy

<!-- atlas-feature: {"id":"F29","scope":"S16","depends_on":["F20","F27"],"deferred":true} -->

## Work packet

**Outcome:** Every safety rule that can be loosened is a named setting with a default, grouped into profiles and per-plugin trust levels, changed only by the owner.

**User journey:** Open Settings → Safety → see every rule with its default and what it protects → pick a profile or change one value after entering the PIN → see the loosened rules marked on the plugin or screen they affect → find each change in the activity log.

**Scope:** [S16](../scopes/S16-safety-policy-and-layered-settings.md). **Feature prerequisites:** [F20](F20-plugin-permissions.md), [F27](F27-interface-look.md) (the owner PIN, T065).

Read [SCOPE.md](../SCOPE.md) for access boundaries; use [AGENT.md](../AGENT.md) for execution/proof rules. Ticket dependencies, not numeric ordering, control implementation.

Context: [D070](../discovery/D070-owner-adopts-pillars.md) records that safety is a default, not a hard barrier; that only the owner may change policy, with the PIN; and that three trust levels (sandboxed, trusted, owner) and three profiles (strict, balanced, open) are adopted. Deferred until the owner activates it.

## T070 — List every rule and put them behind a policy object

<!-- atlas-ticket: {"id":"T070","feature":"F29","status":"deferred","depends_on":["T041","T042"],"evidence":null} -->

**Pillars:** P2, P3, P4

### Outcome and included work

A written inventory of every rule that refuses something today, and a policy object in `atlas-core` that those rules read from. With the default policy, behaviour is identical to now.

### Exclusions

Changing any default; a settings screen; trust levels and profiles (T071, T072); any rule the owner has not agreed can become a setting.

### Implementation and contracts

Inventory in a discovery note: each `ManifestRule`, each capability the registry refuses, each sandbox limit, each host function that is withheld, each pack argument rule, and each [SCOPE.md](../SCOPE.md) rule. For each, state its default, what it protects, and a recommendation: *setting* or *stays fixed*. The owner decides each one; a rule marked *stays fixed* or undecided is not made a setting.

The policy is a typed, versioned structure with a strict default. Enforcement reads the policy at the point of refusal. A policy value is part of the signed-plugin and permission checks, not a second path around them. Rules the owner approved as settings are read from the policy; the rest remain constants.

**Ticket dependencies:** [T041](F20-plugin-permissions.md), [T042](F20-plugin-permissions.md).

### Acceptance criteria

- [ ] The inventory lists every refusing rule with default, purpose and recommendation, and the owner has marked each one.
- [ ] Every rule marked *setting* reads from the policy object.
- [ ] With the default policy, all existing Rust tests and native suites pass unchanged.
- [ ] A test per setting proves it refuses under the default and allows when set, and that no other rule changes.

### Verification

Existing native suites and Rust tests; the new per-setting tests; owner review of the inventory.

### Evidence and closure

None yet.

### Stop conditions

Stop if a rule cannot be made a setting without letting a key, password or raw session reach a plugin or the frontend; record a discovery and ask the owner.

## T071 — Trust levels per plugin

<!-- atlas-ticket: {"id":"T071","feature":"F29","status":"deferred","depends_on":["T070"],"evidence":null} -->

**Pillars:** P2, P3, P4

### Outcome and included work

Each plugin has a trust level: *sandboxed* (today's behaviour), *trusted* (looser limits and more host functions) and *owner* (full freedom, only for plugins the owner installed, with a warning). The level sets which policy values apply to that plugin.

### Exclusions

Changing a level from inside a plugin; automatic promotion; third-party plugins at *owner* level.

### Implementation and contracts

A level is stored per plugin and applied as an overlay on the policy. Each level lists exactly which values it changes, in a table the owner can read on the plugin's page. Raising a level needs the owner's PIN and is recorded in the activity log with the previous level. A plugin's own code and manifest cannot request or read its level beyond what its page shows.

**Ticket dependencies:** [T070](#t070--list-every-rule-and-put-them-behind-a-policy-object).

### Acceptance criteria

- [ ] A new plugin starts *sandboxed* and behaves exactly as today.
- [ ] A trusted and an owner plugin each gain only the values their table lists.
- [ ] Raising a level needs the PIN and appears in the activity log.
- [ ] A hostile plugin that tries to raise its own level is refused.

### Verification

Rust tests per level; the hostile-view fixture extended with a level-change attempt; a native journey for raising and lowering a level.

### Evidence and closure

None yet.

### Stop conditions

Stop if a level requires a plugin to hold a secret it cannot hold today.

## T072 — Profiles and the Safety settings page

<!-- atlas-ticket: {"id":"T072","feature":"F29","status":"deferred","depends_on":["T071","T065"],"evidence":null} -->

**Pillars:** P2, P4, P5, P6

### Outcome and included work

Three profiles (*strict*, *balanced*, *open*) and a Settings → Safety page. Strict is the default and today's behaviour. The page lists each setting, its default and its current value, and marks anything loosened. Only the owner, with the PIN, can change it.

### Exclusions

Per-person policy (that is [F30](F30-layered-settings.md)); synchronising policy to a server.

### Implementation and contracts

A profile is a named set of values over the policy. Any single value may differ from its profile and the page shows it as "changed from profile". Loosened settings also show as a badge on the plugin page or screen they affect. A change writes an activity-log entry naming who changed what from what to what. The page shows the simple profile first, then the per-setting list, then raw values (P5). A plugin has no way to call the policy-changing commands.

**Ticket dependencies:** [T071](#t071--trust-levels-per-plugin), [T065](F27-interface-look.md).

### Acceptance criteria

- [ ] A fresh install is on strict and every existing check passes.
- [ ] Switching to balanced or open changes exactly the values each profile lists, and the page shows them.
- [ ] Changing policy needs the PIN; with no PIN set, a change asks the owner to set one first.
- [ ] Every loosened setting shows where it applies and is in the activity log.
- [ ] The hostile-view suite passes under strict and under open.

### Verification

Rust tests; UI model tests; the hostile-view suite in both profiles; a native journey on the installed build.

### Evidence and closure

None yet.

### Stop conditions

Stop if the page would let a plugin's code reach the policy-changing commands.
