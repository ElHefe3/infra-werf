//! Safety rules the owner chose to make settings (T070, D073): under the
//! strict policy each one refuses exactly as before; under a loosened value it
//! allows; and loosening one value changes nothing else.
use atlas_core::extensions::{Capability, ExtensionPoint};
use atlas_core::plugin::{validate_manifest, validate_manifest_with};
use atlas_core::policy::Policy;
use serde_json::{Value, json};
use std::path::PathBuf;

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
    let mut manifest: Value = serde_json::from_slice(&fixture("invalid", "unsafe_argument")).unwrap();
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
    assert_eq!(codes(&bytes, &Policy::strict()), ["capability_not_available"]);
    let mut loose = Policy::strict();
    loose.manifest.plugin_may_request_terminal = true;
    assert!(codes(&bytes, &loose).is_empty());
}

#[test]
fn r05_an_extension_point_gains_only_the_capability_the_owner_adds() {
    let bytes = fixture("invalid", "capability_not_permitted");
    assert_eq!(codes(&bytes, &Policy::strict()), ["capability_not_permitted"]);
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
