# InfraWerf pillars

Seven statements the whole product is built on. Every ticket from T068 on cites the pillars it serves, and the tracker check rejects a ticket that does not. Owner decision recorded in [D070](discovery/D070-owner-adopts-pillars.md).

A pillar is a direction, not a rule that blocks work. Discussion is welcome whenever a pillar fits badly. What matters is that the **weight** of the change is clear to everyone before it happens; see [Changing a pillar](#changing-a-pillar).

## The pillars

### P1 — The map is home and tells the truth

The map is the first thing you see and the place you return to. It shows what exists and the state of each machine, service and device at a glance, without a click. State is never guessed: stale, unknown and failed look different from healthy ([D028](discovery/D028-health-staleness-is-a-render-time-state.md)). Features act on a thing you can see on the map, so the machine is the unit and a feature is something you do to one.

*Test:* Can someone tell what is wrong, and where, within a few seconds of opening the app? Does the screen show age or uncertainty wherever data could be old? Can the user get back to the map from anywhere in one step?

### P2 — Defaults first, power on demand

A new install works with no setup and is safe by default. Every default, including each safety rule, is a setting the owner may change from where it applies. Safety is a starting position, not a wall. Loosening is deliberate, visible and reversible (see P4).

*Test:* Does this work with no configuration? Is every limit it adds a named setting with a default, rather than a constant? Can the owner change it without editing files?

### P3 — Everything is a building block

Built-in features use the same parts a plugin or a user would: slots, registries, themes, policy. A user can replace or remove a built-in part without a special mode. A feature that needs a private door is a sign the shared parts are not good enough yet, and the fix goes in the parts.

*Test:* Could a plugin have built this? If not, what is missing from the parts? Can the user turn it off or swap it?

### P4 — Nothing happens invisibly

Every change on a machine or in the configuration says what ran, where, as whom and when, and whether it can be undone. Loosened rules show on the thing they affect. Dry runs and undo come before confirmation prompts; confirmation is for what cannot be undone.

*Test:* After this runs, can the owner see who did it and what it changed? Does it use the activity log? Is there a way to preview or reverse it?

### P5 — Progressive depth

One surface serves a first-time user and an expert. The simple view comes first, then the advanced view, then the raw output. The user picks the depth and the app remembers it for that area.

*Test:* Does a beginner get a useful result without reading anything? Is the raw detail one step away, not hidden?

### P6 — Yours to shape, in layers

Layout, theme, density, shortcuts, what the map shows and what the policy allows are all adjustable. Settings come in layers: built-in default, then the shared workspace, then the person. A lower layer overrides a higher one only where the higher layer allows it. All of it is stored with the workspace so it can be backed up and moved.

*Test:* Which layer does this setting live in? Does it have a default? Can a workspace set it for everyone and a person still change it where permitted?

### P7 — Built for more than one person

Several people can share one system, each with their own sign-in, role and settings. Every action carries the person who did it. A single-owner install stays simple: the owner is the first user and nothing asks for a second. Roles are policy, so they follow P2.

*Test:* Does this record an actor? Does it work with one user and with five? Does it respect the role of whoever is acting?

## Citing the pillars in a ticket

Each ticket from T068 on has a line in its body:

```
**Pillars:** P1, P4
```

List the pillars the ticket serves, most important first. If the ticket cannot satisfy a pillar it would normally touch, say so with an exception line that links the discovery note explaining why:

```
**Pillar exception:** P2 — [D0xx](discovery/D0xx-short-name.md)
```

The checker (`python agent/check_tracker.py`) rejects a ticket with no `Pillars` line, an unknown pillar ID, or an exception without a discovery link. Tickets before T068 are not retrofitted; cite pillars on them only when they are reopened.

## Changing a pillar

Anyone may raise a question about a pillar at any time. The weight of what is being proposed decides what must happen first.

| Weight | What it is | Who decides | Record | Reach |
| --- | --- | --- | --- | --- |
| **W1 Clarify** | Better wording, an example, a sharper test. The meaning does not change. | Whoever edits it | The commit and a line in the revision log | None |
| **W2 Interpret** | A ticket needs a pillar read a particular way, or one ticket deviates from it. | The owner, when they accept the ticket | A discovery note and the ticket's `Pillar exception` line | That ticket only |
| **W3 Amend** | Change what a pillar says or tests, or add, remove, merge or reorder pillars. | The owner, before any dependent work | A discovery note, a revision-log entry and a list of tickets that cite the pillar | Everything that cites it |

How to tell them apart: if the answer to "would an existing, accepted ticket now be wrong?" is yes, it is W3. If one new ticket only needs an allowance, it is W2. If nothing accepted could change, it is W1.

A W3 change stops work on tickets that cite the pillar until their owners have been told which of them need review. A W2 exception that is requested twice for the same reason is a signal to raise a W3.

## Revision log

| Date | Weight | Change | Record |
| --- | --- | --- | --- |
| 2026-12-02 | W3 | First version: seven pillars, citation rule and change weights. | [D070](discovery/D070-owner-adopts-pillars.md) |
