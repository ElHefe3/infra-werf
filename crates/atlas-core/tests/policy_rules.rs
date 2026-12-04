//! Safety rules the owner chose to make settings (T070, D073): under the
//! strict policy each one refuses exactly as before; under a loosened value it
//! allows; and loosening one value changes nothing else.
use atlas_core::extensions::{Capability, ExtensionPoint};
use atlas_core::operations::OperationBroker;
use atlas_core::plugin::{validate_manifest, validate_manifest_with};
use atlas_core::plugin_host::{discover_with, schedule_allows, schedule_pauses};
use atlas_core::plugin_install::unpack_within;
use atlas_core::plugin_view::content_security_policy;
use atlas_core::policy::Policy;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Duration;

fn fixture(kind: &str, name: &str) -> Vec<u8> {
    std::fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/plugin-manifests")
            .join(kind)
            .join(format!("{name}.json")),
    )
    .unwrap()
}

fn codes(bytes: &[u8], policy: &Policy) -> Vec<String> {
    match validate_manifest_with(bytes, policy) {
        Ok(_) => Vec::new(),
        Err(issues) => issues.iter().map(|issue| issue.code.code()).collect(),
    }
}

/// The collector manifest with a different argument list.
fn with_argv(argv: &[&str]) -> Vec<u8> {
    let mut manifest: Value =
        serde_json::from_slice(&fixture("invalid", "unsafe_argument")).unwrap();
    manifest["contributions"][0]["command"]["argv"] = json!(argv);
    serde_json::to_vec(&manifest).unwrap()
}

#[test]
fn strict_gives_the_same_answer_as_the_fixed_rules_for_every_fixture() {
    let strict = Policy::strict();
    for kind in ["valid", "invalid"] {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/plugin-manifests")
            .join(kind);
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            let bytes = std::fs::read(&path).unwrap();
            assert_eq!(
                validate_manifest_with(&bytes, &strict),
                validate_manifest(&bytes),
                "{}",
                path.display()
            );
        }
    }
}

#[test]
fn r04_the_terminal_capability_can_be_requested_only_when_allowed() {
    let bytes = fixture("invalid", "capability_not_available");
    assert_eq!(
        codes(&bytes, &Policy::strict()),
        ["capability_not_available"]
    );
    let mut loose = Policy::strict();
    loose.manifest.plugin_may_request_terminal = true;
    assert!(codes(&bytes, &loose).is_empty());
}

#[test]
fn r05_an_extension_point_gains_only_the_capability_the_owner_adds() {
    let bytes = fixture("invalid", "capability_not_permitted");
    assert_eq!(
        codes(&bytes, &Policy::strict()),
        ["capability_not_permitted"]
    );
    let mut loose = Policy::strict();
    loose
        .capabilities
        .extra
        .entry(ExtensionPoint::ServerBadge)
        .or_default()
        .insert(Capability::SshSession);
    assert!(codes(&bytes, &loose).is_empty());
    // A different point or capability does not unlock it.
    let mut other = Policy::strict();
    other
        .capabilities
        .extra
        .entry(ExtensionPoint::MenuItem)
        .or_default()
        .insert(Capability::SshSession);
    assert_eq!(codes(&bytes, &other), ["capability_not_permitted"]);
}

#[test]
fn r06_a_forbidden_program_is_allowed_only_by_name() {
    let bytes = fixture("invalid", "forbidden_program");
    assert_eq!(codes(&bytes, &Policy::strict()), ["forbidden_program"]);
    let mut loose = Policy::strict();
    loose.packs.allowed_programs.insert("bash".into());
    assert!(codes(&bytes, &loose).is_empty());
    // Allowing one program does not allow another.
    let sh = with_argv(&["sh", "x"]);
    assert_eq!(codes(&sh, &loose), ["forbidden_program"]);
    // Nor does it allow a shell character in an argument.
    let injected = with_argv(&["bash", "x;reboot"]);
    assert_eq!(codes(&injected, &loose), ["unsafe_argument"]);
}

#[test]
fn r07_argument_form_follows_the_policy_but_never_admits_shell_quoting() {
    let pattern = with_argv(&["systemctl", "list-units", "lab-*-backup.service"]);
    assert_eq!(codes(&pattern, &Policy::strict()), ["unsafe_argument"]);
    let mut loose = Policy::strict();
    loose.packs.extra_argument_characters = "*?[]".into();
    assert!(codes(&pattern, &loose).is_empty());
    // A character the owner did not add is still refused.
    assert_eq!(
        codes(&with_argv(&["cat", "a;b"]), &loose),
        ["unsafe_argument"]
    );
    // Quotes, backslashes and spaces are refused by the policy itself.
    for bad in ["'", "\"", "\\", " ", "`"] {
        loose.packs.extra_argument_characters = bad.into();
        assert!(loose.check().is_err(), "{bad:?}");
    }
}

#[test]
fn r07_argument_counts_and_length_follow_the_policy() {
    let many = with_argv(&["echo"; 17]);
    assert_eq!(codes(&many, &Policy::strict()), ["unsafe_argument"]);
    let mut loose = Policy::strict();
    loose.packs.max_arguments = 20;
    assert!(codes(&many, &loose).is_empty());
    let long = "a".repeat(201);
    let bytes = with_argv(&["cat", &long]);
    assert_eq!(codes(&bytes, &Policy::strict()), ["unsafe_argument"]);
    loose.packs.max_argument_chars = 300;
    assert!(codes(&bytes, &loose).is_empty());
}

#[test]
fn r03_size_and_count_limits_follow_the_policy() {
    let minimal = fixture("valid", "minimal");
    assert!(codes(&minimal, &Policy::strict()).is_empty());
    let mut small = Policy::strict();
    small.manifest.max_manifest_bytes = 100;
    assert_eq!(codes(&minimal, &small), ["too_large"]);

    let full = fixture("valid", "full");
    assert!(codes(&full, &Policy::strict()).is_empty());
    let mut few = Policy::strict();
    few.manifest.max_contributions = 1;
    assert_eq!(codes(&full, &few), ["too_many_contributions"]);
}

#[test]
fn loosening_one_rule_leaves_every_other_fixture_result_alone() {
    let mut loose = Policy::strict();
    loose.packs.extra_argument_characters = "*".into();
    for entry in std::fs::read_dir(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plugin-manifests/invalid"),
    )
    .unwrap()
    {
        let path = entry.unwrap().path();
        let bytes = std::fs::read(&path).unwrap();
        if path.file_stem().unwrap() == "unsafe_argument" {
            continue;
        }
        assert_eq!(
            codes(&bytes, &loose),
            codes(&bytes, &Policy::strict()),
            "{}",
            path.display()
        );
    }
}

#[test]
fn r03_only_the_allowed_number_of_plugin_folders_is_read() {
    let directory = tempfile::tempdir().unwrap();
    for name in ["a", "b", "c"] {
        let folder = directory.path().join(name);
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(
            folder.join("infrawerf-plugin.json"),
            fixture("valid", "minimal"),
        )
        .unwrap();
    }
    let skipped = |policy: &Policy| {
        discover_with(directory.path(), policy)
            .1
            .iter()
            .filter(|plugin| {
                plugin
                    .problems
                    .iter()
                    .any(|p| p.contains("plugin folders are read"))
            })
            .count()
    };
    assert_eq!(skipped(&Policy::strict()), 0);
    let mut few = Policy::strict();
    few.manifest.max_plugin_folders = 2;
    assert_eq!(skipped(&few), 1);
}

#[test]
fn r13_the_archive_size_limit_follows_the_policy() {
    use atlas_core::plugin_install::InstallProblemCode;
    let six_mib = vec![0u8; 6 * 1024 * 1024];
    let too_large = |limit: u64| {
        unpack_within(&six_mib, limit).is_err_and(|e| e.code == InstallProblemCode::TooLarge)
    };
    let strict = Policy::strict();
    assert!(too_large(strict.install.max_archive_bytes));
    let mut big = Policy::strict();
    big.install.max_archive_bytes = 8 * 1024 * 1024;
    // Past the size check the bytes are still not an archive, so it fails
    // for a different reason.
    assert!(!too_large(big.install.max_archive_bytes));
}

#[test]
fn r16_schedule_bounds_and_the_failure_limit_follow_the_policy() {
    let strict = Policy::strict().schedule;
    assert!(!schedule_allows(1, &strict));
    assert!(schedule_allows(5, &strict));
    assert!(!schedule_allows(24 * 60 + 1, &strict));
    assert!(!schedule_pauses(2, &strict));
    assert!(schedule_pauses(3, &strict));
    let mut loose = Policy::strict();
    loose.schedule.min_minutes = 1;
    loose.schedule.max_minutes = 7 * 24 * 60;
    loose.schedule.failure_limit = 10;
    assert!(schedule_allows(1, &loose.schedule));
    assert!(schedule_allows(7 * 24 * 60, &loose.schedule));
    assert!(!schedule_pauses(3, &loose.schedule));
    assert!(schedule_pauses(10, &loose.schedule));
}

#[test]
fn r17_command_budgets_may_be_lowered_always_and_raised_only_by_the_policy() {
    let strict = Policy::strict().commands;
    let within = |secs: u64, bytes: usize, policy: &atlas_core::policy::CommandPolicy| {
        OperationBroker::within(Duration::from_secs(secs), bytes, policy).is_ok()
    };
    assert!(within(30, 64 * 1024, &strict));
    assert!(within(5, 1024, &strict));
    assert!(!within(31, 64 * 1024, &strict));
    assert!(!within(30, 64 * 1024 + 1, &strict));
    let mut loose = Policy::strict();
    loose.commands.max_duration_secs = 120;
    loose.commands.max_output_bytes = 1024 * 1024;
    assert!(within(120, 1024 * 1024, &loose.commands));
    assert!(!within(121, 1024 * 1024, &loose.commands));
}

#[test]
fn r12_a_plugin_page_reaches_the_network_only_at_the_owner_level_and_only_where_listed() {
    let mut policy = Policy::strict();
    let base = content_security_policy("t", &policy.view, false);
    assert!(base.contains("connect-src 'self';"));
    policy.view.owner_level_connect_origins = vec!["https://api.example.org".into()];
    // The list alone changes nothing for an ordinary plugin.
    assert_eq!(content_security_policy("t", &policy.view, false), base);
    let wide = content_security_policy("t", &policy.view, true);
    assert!(wide.contains("connect-src 'self' https://api.example.org;"));
    // Everything else about the page policy is unchanged.
    assert_eq!(
        wide.replace("'self' https://api.example.org", "'self'"),
        base
    );
}

#[test]
fn r09_and_r11_strict_limits_are_todays_values() {
    let strict = Policy::strict();
    assert_eq!(
        strict.sandbox,
        atlas_core::plugin_sandbox::SandboxLimits::default()
    );
    assert_eq!(
        strict.view.max_connections,
        atlas_core::plugin_view::MAX_CONNECTIONS
    );
    assert_eq!(
        strict.view.max_pending,
        atlas_core::plugin_view::MAX_PENDING
    );
    let mut loose = Policy::strict();
    loose.sandbox.fuel = 1_000;
    let round = Policy::from_json(&loose.to_json()).unwrap();
    assert_eq!(round.sandbox.fuel, 1_000);
    assert_eq!(round.sandbox.memory_bytes, strict.sandbox.memory_bytes);
}

#[test]
fn t071_only_the_owner_level_page_gets_the_listed_origins_and_levels_scale_only_listed_limits() {
    use atlas_core::safety_level::{SafetyLevel, page_may_connect, sandbox_limits};
    let strict = Policy::strict();
    assert_eq!(
        sandbox_limits(&strict, SafetyLevel::Sandboxed),
        strict.sandbox
    );
    let owner = sandbox_limits(&strict, SafetyLevel::Owner);
    assert_eq!(owner.recursion_depth, strict.sandbox.recursion_depth);
    assert_eq!(owner.module_bytes, strict.sandbox.module_bytes);
    assert!(owner.fuel > strict.sandbox.fuel);
    assert!(page_may_connect(SafetyLevel::Owner));
    assert!(!page_may_connect(SafetyLevel::Trusted));
    // No host function lets a plugin read or change a level.
    for (name, _, _) in atlas_core::plugin_sandbox::HOST_FUNCTIONS {
        assert!(!name.contains("level"), "{name}");
    }
}
