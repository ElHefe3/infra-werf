# T060 acceptance — dark theme on the installed build

Date: 2026-12-03. Feature: F27 / S14. Ticket: T060.
Revision: 237152c
Result: pass

The owner ran the [S14 owner checklist](S14-owner-checklist.md) on the installed 0.1.14 build (installer SHA-256 `5A3572E9…7115827`) and finished it with the recheck on the installed 0.1.15 build (installer SHA-256 `04915312…F964E43E49`, installed `atlas-native.exe` SHA-256 `334B0B9C…E5D5A357`), on their own workspace (backed up before each install: `pre-0.1.14-install-20261203-104912`, `pre-0.1.15-install-20261203-112252`). The ticked checklist is the record of their answers; they confirmed the recheck with "lgtm". Branch `docs/pillars`; nothing pushed.

## Criteria

| Criterion | Result |
| --- | --- |
| All text, status pills, buttons, inputs, dialogs and map labels are legible in dark, in both looks. | Pass (owner, on 0.1.15). Left unticked on 0.1.14; ticked in the recheck. |
| The theme switch names its action; the default follows Windows until a choice is saved. | Pass (owner): the switch names its action. Following Windows before a choice is saved is covered by `ui/look.test.ts`; the owner's workspace already had a saved choice. |

## Notes

No change was needed for this ticket between 0.1.14 and 0.1.15; the recheck was only for the box left unticked.
