# T054 acceptance — patterns in pack arguments

Date: 2026-12-06. Feature: F26 / S13. Ticket: T054.
Revision: c203eb6
Result: pending the owner's decision in D078

Branch `feature/s13-api-v3`, from `feature/t057-findings-overview`; nothing pushed. Checked on a release build (`target/release/atlas-native.exe`, 0.1.18) against the disposable Linux fixture only. The fixture image was rebuilt for the new fake `systemctl` answers (`localhost/atlas-linux-fixture:20261026`).

## What changed

From plugin API v3, an argument a pack wrote may hold `* ? [ ]`. Not the program name, and never a value filled in from discovery. The plugin page says when a command uses them. Arguments still reach the server single-quoted, so the remote shell does not expand them. The reasoning for the stop condition is in [D078](../discovery/D078-pack-argument-patterns.md).

## Criteria

- **A pack can list `lab-*-backup.service` units; the reference plugin's failing list shows only backups.**
  - Native suite `plugin-backups`: the failing list asks for `*backup*.service`. The fixture's `systemctl` matches the pattern itself, as the real one does, and leaves out a failed `fixture-web.service`.
- **Manifest tests cover the new characters; older API versions still refuse them.**
  - `match_characters_are_allowed_after_the_program_from_v3`, and the policy test `argument_rule_follows_the_policy`.

## Open

- **The owner confirms D078:** patterns with any allowed program, or only a list such as `systemctl` and `journalctl`.
