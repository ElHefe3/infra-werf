# S17 acceptance — Safety settings page

Date: 2026-12-03. Scope: S17. Feature: F31. Ticket: T072.
Revision: fe29cbf
Result: pass

Branch `docs/pillars`; nothing pushed. T072's criteria were verified on 2026-12-03 ([T072-acceptance](T072-acceptance.md)); it could only close once S14 and S16 passed, which they now have ([S14](S14-acceptance.md), [S16](S16-acceptance.md)).

## Gate

| Gate item | Result |
| --- | --- |
| A fresh install is on strict and every existing check passes. | Pass: `tests/policy_store.rs`, the native Safety suite, and the native suites on the release build (T072). |
| Changing policy needs the PIN, and a plugin cannot reach the policy-changing commands. | Pass: the policy commands answer only the main window, refuse with no PIN set and while locked (T072); the hostile-view suite passes under strict and open. |
| Every loosened setting shows where it applies and is in the activity log. | Pass: marks on the Safety page, the loosened count on plugin pages, and the activity entries (T072). |
| The owner accepts the Safety page on the installed build. | Pass: accepted with T065 on 2026-12-03 ([T065-acceptance](T065-acceptance.md)); the page is present on the installed 0.1.15 and 0.1.16 builds. |
