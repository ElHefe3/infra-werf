# Discovery records

Use one file per meaningful finding: `D005-short-description.md`, continuing the ID sequence. Record facts that change implementation, constraints, tests or sequencing; do not create entries for routine successful commands.

Each entry needs: ID/title, date, state (`verified`, `hypothesis`, `resolved`, `superseded`), affected ticket IDs, **Finding**, **Evidence**, **Consequence**, **Follow-up**. Evidence names the dated command/file/official source and its small relevant result. Distinguish presence from functional proof. Update disproved hypotheses and link their resolution rather than erasing history.

Link important discoveries from affected feature packets and the checkpoint. Never paste keys, passwords, pairing/device secrets, raw protected configurations, secret environment values or full logs. Use safe summaries/fixtures.

## Seed findings

- [D001 Runtime selection](D001-runtime-selection.md)
- [D002 Rust host](D002-rust-host.md)
- [D003 Android prerequisites](D003-android-prerequisites.md)
- [D004 Migration baseline](D004-migration-baseline.md)

## Findings during tracker establishment

- [D005 Edit-approval observations and limits](D005-edit-approval-observations.md)
- [D006 Separate SSH catalog version error](D006-separate-ssh-catalog-error.md)

## Findings during implementation

- [D007 Native tool paths, sandbox context, UAC and Android prerequisites](D007-native-setup-boundaries.md)
- [D008 Android native-library symbolic-link permission](D008-android-symlink-permission.md)
- [D009 Tracker fixture preconditions after real ticket completion](D009-tracker-fixture-state.md)
- [D010 Android SDK platform package metadata](D010-android-sdk-package-metadata.md)
- [D011 SQLite ownership, recovery and concurrent writers](D011-sqlite-owner-and-writer-boundary.md)
- [D012 Migration schema-prefix and WAL-size review findings](D012-snapshot-review-guards.md)
- [D013 Desktop-first delivery and native WebView2 proof](D013-native-desktop-proof.md)
- [D014 Desktop operation foundation before phone integration](D014-desktop-guard-phasing.md)
- [D015 Strict operation decoding and cancellation admission](D015-operation-decoding-and-admission.md)
- [D016 Real OpenSSH trust/identity verification and native cleanup](D016-real-openssh-verification.md)
- [D017 Explicit desktop-first feature entry](D017-desktop-feature-entry.md)
- [D018 SFTP transport and transactional page lifecycle](D018-sftp-process-and-page-lifecycle.md)
- [D019 SFTP mutation outcomes and filename encoding](D019-sftp-mutation-outcomes.md)
- [D020 Desktop release complete; mobile is future development](D020-desktop-release-mobile-future.md)
- [D021 Transfer publication, cleanup and build-cache boundaries](D021-transfer-publication-and-build-cache.md)
- [D022 Windows agent proof and fresh sudo semantics](D022-windows-agent-and-fresh-sudo.md)
- [D023 Windows SSH log sharing and pre-auth gate](D023-windows-ssh-log-sharing.md)
- [D024 Windows UI capture mismatch](D024-windows-ui-capture-mismatch.md)
- [D025 Banner-safe OpenSSH diagnostics](D025-banner-safe-openssh-diagnostics.md)
- [D026 Active authenticated sessions hold the native lifecycle lease](D026-active-session-lifecycle-count.md)
- [D027 Protected staging must outlive its view only for cleanup](D027-protected-stage-session-lifecycle.md)
- [D028 Health staleness is derived from observation age at render time](D028-health-staleness-is-a-render-time-state.md)
- [D029 Windows sandbox restrictions affect temporary SQLite integration tests](D029-windows-temp-sqlite-sandbox.md)
- [D030 Windows ConPTY startup needs explicit handle and trust setup](D030-windows-conpty-terminal-startup.md)
- [D031 Live workload identities stay bound to their authenticated SSH host](D031-workload-inventory-host-binding.md)
- [D032 Sandboxed tool resolution and loopback fixtures](D032-sandboxed-tool-resolution-and-loopback-fixtures.md)
- [D033 Workload identity binds the resolved SSH profile and verified key](D033-workload-identity-binds-ssh-profile.md)
- [D034 Log bounds are applied at UTF-8 character boundaries](D034-utf8-safe-log-bounds.md)
- [D035 Workload control daemon and uncertainty recovery](D035-workload-control-daemon-and-recovery.md)
- [D036 Parity checker provenance fields](D036-parity-checker-provenance-fields.md)
- [D037 Windows asyncio child-process fixture behavior](D037-windows-asyncio-child-process-fixture.md)
- [D038 Windows Tauri launcher handoff](D038-windows-tauri-launcher-handoff.md)
- [D039 Terminal locked-state assertion](D039-terminal-locked-state-assertion.md)
- [D040 mise roots inside the Codex sandbox](D040-mise-data-root-in-codex-sandbox.md)
- [D041 Tauri NSIS app-data lifecycle](D041-tauri-nsis-user-data-lifecycle.md)
- [D042 Existing native store and recovery snapshot](D042-existing-native-store-and-recovery.md)
- [D043 Current Windows SSH agent has no loaded identities](D043-current-ssh-agent-has-no-loaded-identities.md)
- [D044 Installed-app review distinguishes the release from the development window](D044-installed-app-review-and-ssh.md)
- [D045 Product branding and storage identity are separate](D045-product-name-and-storage-identity.md)
- [D046 Desktop retest and SSH compatibility](D046-desktop-retest-and-ssh-compatibility.md)
- [D049 draw.io embedding and document integration](D049-drawio-embedding-is-a-document-integration.md)
- [D050 Installed program lives in a Codex package cache](D050-installed-program-is-in-codex-package-cache.md)
- [D051 Owner activates remote applications and loopback forwarding](D051-owner-activates-remote-applications.md)
- [D052 Owner direction: InfraWerf as an open-source plugin platform](D052-plugin-platform-direction.md)
- [D053 Owner activates extensibility (S12) and starts T037](D053-owner-activates-extensibility.md)
- [D054 Eight native suites fail at add_server since alias discovery](D054-native-suites-conflict-with-alias-discovery.md)
- [D055 Plugin choices belong to each owner, in one Settings screen](D055-plugin-choices-belong-to-the-owner-in-settings.md)
- [D056 A categorised main menu with detachable category copies](D056-categorised-detachable-main-menu.md)
- [D057 Rule 6 widens to reviewed read-only pack commands](D057-reviewed-read-only-pack-commands.md)
- [D063 The Claude desktop shell is also a packaged (redirected) context](D063-claude-desktop-shell-is-also-packaged.md)
- [D064 Detachable menu categories are disabled](D064-menu-pop-outs-disabled.md)
- [D065 The owner requests an interface redesign](D065-owner-requests-interface-redesign.md)
- [D066 Discovered apps are cached on this PC and carry their own icons](D066-cached-app-discovery-and-icons.md)
- [D067 An owner PIN hides sensitive details and gates protected views](D067-owner-pin.md)
- [D068 The glib advisory affects a Linux-only dependency](D068-glib-advisory-is-linux-only.md)
- [D069 Triage of the first security-scan results](D069-security-scan-triage-2026-11-20.md)
- [D070 The owner adopts product pillars](D070-owner-adopts-pillars.md)
- [D071 Decisions from the server threat model](D071-server-design-decisions.md)
- [D072 Certificate plan for the headless server](D072-certificate-plan.md)
- [D073 Inventory of safety rules](D073-safety-rule-inventory.md)
- [D074 Native suites have drifted from the interface since T066](D074-native-suites-stale-since-t066.md)
- [D075 Owner accepts the balanced and open profile values](D075-profile-values-accepted.md)
