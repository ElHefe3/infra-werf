# D075 — Owner accepts the balanced and open profile values

Date: 2026-12-02. State: resolved. Affected tickets: T072. Related: [D073](D073-safety-rule-inventory.md), [F31](../features/F31-safety-settings-page.md).

## Decision

The owner accepted the profile values in `crates/atlas-core/src/profiles.rs` with three changes from the proposal:

1. **Balanced shortest schedule is 2 minutes**, not 1. One job run opens about ten SSH sessions; once a minute would keep a server busy. Open keeps 1 minute.
2. **Balanced adds no argument characters.** Open adds only `*` and `?`. Without a shell these are literal text, but they widen what a reviewed read-only command can match, and no pack needs them yet.
3. **`[ ] { } ~` are not added by any profile.** They enable nothing a pack uses, and `~` suggests a home-directory expansion that never happens.

Everything else was accepted as proposed: size, time and count limits only.

| Setting | Strict | Balanced | Open |
| --- | --- | --- | --- |
| Manifest size | 64 KiB | 256 KiB | 1 MiB |
| Contributions per plugin | 64 | 128 | 256 |
| Pack arguments per command | 16 | 32 | 64 |
| Characters per argument | 200 | 400 | 1,000 |
| Extra argument characters | none | none | `*` `?` |
| Sandbox fuel | 50,000,000 | 100,000,000 | 400,000,000 |
| Sandbox memory | 16 MiB | 32 MiB | 64 MiB |
| Requests to InfraWerf per run | 200 | 400 | 1,000 |
| Plugin archive size | 5 MiB | 20 MiB | 50 MiB |
| Shortest schedule | 5 min | 2 min | 1 min |
| Longest schedule | 1 day | 1 day | 7 days |
| Stops after N failures | 3 | 5 | 10 |
| Command output kept | 64 KiB | 256 KiB | 1 MiB |
| Command time limit | 30 s | 120 s | 600 s |

Balanced loosens 12 settings and open 14. No profile changes the terminal capability, capability extras, allowed programs, the wide sudo exception, page origins or page limits; those stay single choices on the Safety page. Fixed rules are unchanged by any profile or level.
