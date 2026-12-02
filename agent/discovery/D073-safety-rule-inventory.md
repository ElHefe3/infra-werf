# D073 — Inventory of safety rules (T070)

Date: 2026-12-02. State: resolved (inventory complete; the owner marked the rules on 2026-12-02). Affected tickets: T070, T071, T072. Related: [D070](D070-owner-adopts-pillars.md), [PILLARS.md](../PILLARS.md) P2, [SCOPE.md](../SCOPE.md).

## Finding

Today every refusal is a constant in the code. This note lists them in groups, with the value in force, what each protects and a recommendation. A rule marked **Setting** would read its value from the policy and keep today's value as the strict default. A rule marked **Fixed** stays a constant. **Owner** means the rule touches credentials, sessions or sudo and needs the owner's own decision before it can ever be loosened ([S16](../scopes/S16-safety-policy-and-layered-settings.md) stop boundary).

Nothing here changes behaviour. The strict default reproduces every value below.

## Inventory

| ID | Rule | Today | Where | Protects | Recommend |
| --- | --- | --- | --- | --- | --- |
| R01 | Manifest shape: valid JSON, types, known and required fields, ID, name, version, URL and text formats (24 codes) | Fixed format | `plugin.rs` `ManifestRule` | A parseable, unambiguous manifest | **Fixed**: correctness, not a safety choice |
| R02 | Reserved plugin ID prefixes | `builtin`, `infrawerf` | `plugin.rs` | A plugin passing as a built-in | **Fixed** |
| R03 | Size and count limits | Manifest 64 KiB; 64 contributions; 64 plugin folders read | `plugin.rs`, `plugin_host.rs` | Resource exhaustion by a large manifest or folder | **Setting** |
| R04 | A plugin may not request the interactive terminal capability | Refused | `plugin.rs` `plugin_may_request` | A plugin typing into the owner's terminal | **Setting** (owner level only) |
| R05 | Capabilities each extension point may declare | Per-point list, 11 points | `extensions.rs` `permitted` | A contribution using a power its kind should not have | **Setting** (trusted and owner levels widen) |
| R06 | Programs a pack may not run | 72 names: shells, interpreters, sudo and su, network clients, file-changing tools | `plugin.rs` `FORBIDDEN_PROGRAMS` | A pack changing or leaving the server | **Setting** (owner sees exact commands, D057) |
| R07 | Pack argument form | 1–200 characters of letters, digits and `_ . , : / = + @ % -`; at most 16 arguments and 4 parameters; no placeholder as the program | `plugin.rs` | Shell tricks and oversized commands | **Setting** for the character set and counts (allow patterns, T054) |
| R08 | Packs are argument lists with no shell and no sudo | Structural | `plugin.rs`, `operations.rs` | Shell injection | **Fixed**: how commands run, not a limit |
| R09 | Sandbox limits | Fuel 50,000,000; memory 16 MiB; recursion 256; 200 host calls; request 64 KiB; answer 256 KiB; 50 log lines of 300 characters; result 64 KiB; module 4 MiB | `plugin_sandbox.rs` `SandboxLimits` | A runaway or greedy module | **Setting** (10 values) |
| R10 | Host functions that return keys, passwords or raw sessions do not exist | None exist | `plugin_sandbox.rs` `HOST_FUNCTIONS` | Credentials reaching plugin code | **Owner**: recommend Fixed |
| R11 | Plugin pages: loopback server limits | 16 connections, 32 pending, header 16 KiB, body 64 KiB, asset 5 MiB, 10 s timeout | `plugin_view.rs` | Denial of service by a page | **Setting** |
| R12 | Plugin page content policy | `default-src 'none'; script-src 'self'`, no network from the page | `plugin_view.rs` | A page calling out or loading other sites | **Setting** (owner level only) |
| R13 | Install limits | Archive 5 MiB; sources: folder, zip, tar.gz, https address the owner chose; fetched only when Install is pressed | `plugin_install.rs` | Large or surprise downloads | **Setting** for the size; sources **Fixed** |
| R14 | Install path and integrity checks | Relative paths only, no climbing out, no special entries; file hash recorded and rechecked at every start | `plugin_install.rs` | A plugin writing outside its folder or changing after review | **Fixed** |
| R15 | Signatures | Checked only when the owner supplies the author's key; no key trusted by default | `plugin_install.rs` | Tampered archives | Already the owner's choice (D058) |
| R16 | Schedule bounds | Every 5 to 1,440 minutes; stops after 3 failures | `plugin_host.rs` | Hammering a server; runaway loops | **Setting** |
| R17 | Command budgets | 64 KiB output; a fixed maximum duration | `operations.rs` | Memory and time use | **Setting** |
| R18 | Elevation | Never implied by trust; one named exception per plugin, server and action; no sudo in packs | `plugin_host.rs`, SCOPE rules 4 and 6 | A plugin gaining root | **Owner**: recommend Fixed |
| R19 | Activity history size | The existing history limit | `plugin_host.rs` | Disk growth | Already a setting |

## SCOPE.md access rules

| Rule | Summary | Recommend |
| --- | --- | --- |
| 1 | Overview keeps only approved baseline inventory and health | **Fixed** |
| 2 | Protected data is fetched on demand after authentication | **Owner**: Fixed |
| 3 | Keys stay outside the frontend, database, logs and evidence | **Owner**: Fixed |
| 4 | Each privileged operation asks for sudo and names its action | **Owner**: Fixed |
| 5 | Lock, expiry or revocation closes protected sessions | **Owner**: Fixed |
| 6 | Allowlisted operations; arbitrary input only in the owner's own terminal; read-only pack commands after review (D057) | **Setting** to widen what packs may run (R06, R07); the terminal rule stays |
| 7 | Protected uploads stage, preview, then elevate | **Fixed** |
| 8 | Tests never change real infrastructure | **Fixed**: a testing rule, not a runtime one |

## Owner decisions, 2026-12-02

The owner marked the rows as follows. For each **Setting**, T070 builds the policy value and a test that the strict default refuses and a loosened value allows.

| Rows | Decision |
| --- | --- |
| R03, R09, R11, R13 (archive size), R16, R17 | **Settings.** All limits and counts, each keeping today's value as the strict default. |
| R04, R05, R06, R07 | **Settings.** The terminal capability, the capabilities per extension point, the forbidden program list and the argument form. R08 (no shell, argument lists) stays fixed. |
| R12 | **Setting, owner level only.** Only a plugin the owner installed and set to the owner level may have a looser page policy, with a visible warning. |
| R18 | **Setting, narrowly.** The owner may widen where a named elevation exception applies. A plugin still never receives a sudo password, each privileged action still asks, and packs still cannot run sudo. |
| R10 | **Fixed.** No host function returns keys, passwords or raw sessions. |
| SCOPE.md rules 2, 3 and 5 | **Fixed.** Protected data on demand, keys outside the frontend and logs, and lock closing sessions. |
| SCOPE.md rule 4 | **Fixed**, except as R18 narrows it. |
| SCOPE.md rule 6 | **Setting** through R06 and R07; the owner's own terminal rule stays. |
| R01, R02, R08, R13 (sources), R14, SCOPE.md rules 1, 7 and 8 | **Fixed**, as recommended. |
| R15, R19 | Already the owner's choice; unchanged. |

The three credential-adjacent groups the owner did not loosen (R10 and SCOPE rules 2, 3, 5) cannot be changed by any profile or trust level. A later change needs its own decision note.

## Consequence

T070 implements the policy object only for rows the owner marks as a setting. Trust levels (T071) and profiles (T072) take their values from this list: *balanced* and *open* can only differ from *strict* on rows marked Setting.

## Follow-up

T070 implements the policy object for the rows marked Setting (R03, R04, R05, R06, R07, R09, R11, R12, R13 size, R16, R17, R18), with the strict default reproducing today's values.
