# T065 — Owner checklist for the PIN on the installed build

Not evidence yet: this is what the owner runs. The results become `T065-acceptance.md`. Also covers the T072 Safety page, which depends on the PIN.

**Build:** InfraWerf 0.1.13, NSIS installer from revision `2ff1cff`, installed 2026-12-03. Installer SHA-256 `DBCC3C717B6A2A220DED82CCD5C0BFF3A5676B0FFE24AC8D1868DDE16E6FB087`; installed `atlas-native.exe` SHA-256 `01FC66199BB3004413CA2462AE4C7B1A17638446EE11B4D1C78352D8284A33D4`.
**Workspace:** the owner's own (`%APPDATA%\dev.atlas.workspace`), backed up first to `pre-0.1.13-install-20261203-000315` with SHA-256 sums (`SHA256SUMS`).
**Server:** `spare-pc`. Every step only reads; nothing is changed on the server and no sudo is used.

A PIN was already set on 2026-11-18 (`pin.json` exists). If you do not remember it, quit InfraWerf, delete `pin.json`, start again and set a new one. The backup keeps the old file.

## Before you start

- [ ] InfraWerf opens and shows your seven servers.
- [ ] Settings → PIN says a PIN is set.

## 1. Locked: protected views refuse until the PIN is entered (criterion 1)

Press **Lock now** in the top bar (or wait 5 minutes). Then, on `spare-pc`:

- [ ] Open the workspace → **Files** → Open file session: the PIN prompt appears. Cancel: nothing opens.
- [ ] Same again, enter the PIN: the file list opens.
- [ ] Within 5 minutes, **Terminal** and a workload's **details** open without asking again.
- [ ] **Apps**: opening an application works without asking again.

## 2. Hidden details (criterion 2)

Press **Lock now**.

- [ ] The host key fingerprint on `spare-pc` shows as dots with a **Show** button.
- [ ] On the Apps tab, an app's ⓘ details (port, address, process) are hidden until you enter the PIN.
- [ ] After unlocking, wait 5 minutes without pressing anything: they hide again.

## 3. Storage and wrong PINs (criterion 3)

- [ ] Enter a wrong PIN 5 times: further tries are refused for a while ("Too many wrong PINs").
- [ ] Quit and restart InfraWerf: the wait is still there; it was not reset by the restart.
- [ ] Open `pin.json` in Notepad: it holds a salt and a hash, not your PIN. (I can check this for you instead.)

## 4. Lock now closes what is open (criterion 4)

Unlock, then open on `spare-pc`: a Files session, a Terminal, a workload's details and an application window. Press **Lock now**.

- [ ] Files, Terminal and workload details close or show as locked.
- [ ] The application window closes.

## 5. Without a PIN nothing changes (criterion 5)

Optional, because it removes your PIN: Settings → PIN → remove it.

- [ ] Files, Terminal, workload details and apps open with no prompt; fingerprints show plainly.
- [ ] Set the PIN again afterwards.

## T072 — Safety page (needs the PIN)

- [ ] Settings → **Safety** shows Strict, "Matches the Strict profile exactly", nothing loosened.
- [ ] Locked, choosing **Balanced** asks for the PIN; after it, "Balanced profile in force" and 12 settings loosened.
- [ ] Settings → Plugin activity lists "Safety policy" with the change.
- [ ] Choose **Strict** again.

## Reply

Tell me which boxes passed and anything that looked wrong. I will write `T065-acceptance.md` and, if it passes, close T065 and T072.
