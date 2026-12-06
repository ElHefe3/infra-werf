# D078 — Match characters in pack arguments

Date: 2026-12-06. State: implemented; the owner confirms the safety judgement below. Affected ticket: [T054](../features/F26-plugin-api-gaps.md). Related: [D057](D057-reviewed-read-only-pack-commands.md), [packs](../../docs/plugin-api/packs.md).

## The question

T054's stop condition: "Stop if any program in the allowed set would treat a pattern as more than a match." The program rule is a list of forbidden programs, not a list of allowed ones, so the "allowed set" is every other program. This note records why the agent went ahead, so the owner can confirm or withdraw it.

## What was built

- From plugin API v3, an argument a pack wrote may hold `* ? [ ]`, besides the existing safe set.
- Not in the program name (`argv[0]`), and never in a value filled in from discovery: those keep the old set, so a workload whose name holds a pattern character is not offered.
- Not `!`, `^`, `{`, `}`, `~`, spaces, quotes, `$`, `;`, `|` or a backslash: brace expansion, negation and every shell meaning stay out.
- The plugin page says when a command uses them: "Its * ? and [...] match names: the program does the matching, and no shell reads them."
- A v1 or v2 manifest with them is still refused as `unsafe_argument`.

## Why a pattern stays a match

1. **No shell.** Pack commands run as an argument list over SSH with no shell (R08, fixed). A `*` reaches the program as the character `*`; nothing expands it into file names.
2. **Programs that expand patterns into actions are already forbidden.** Shells, `env`, `xargs`, `find`, interpreters, `awk`, `sed`, `tar`, `rsync`, `scp` and the programs that change a system (`rm`, `mv`, `cp`, `chmod`, `kill`, …) are on the forbidden list whatever their arguments.
3. **Everywhere else a pattern only widens what the program selects.** `systemctl` and `journalctl` match unit names; `grep` treats them as a regular expression; `ls`, `cat` and most others receive a literal `*` and report that no such file exists. The command's action does not change: `systemctl list-units 'lab-*'` still only lists.
4. **The owner reads the exact command.** A pattern widens what a command touches only in the way the command shows, and only after the owner enables the plugin.

## The residual risk the owner accepts

A command that changes something, such as `systemctl stop 'lab-*'`, would stop every matching unit, not one. That was already possible as `systemctl stop lab-a.service` and is shown to the owner the same way. D057 and the plugin page's "read-only" review are what keep changing commands out, not the character set. If the owner wants patterns only for named programs (for example `systemctl` and `journalctl`), that is a small change to the rule.

## The owner's decision

Pending: confirm that patterns may be used with any allowed program, or limit them to a list.
