//! The owner's stored policy (T072): strict on a fresh install, profiles and
//! single values, persistence, the activity log, and the strict fallback.
use atlas_core::policy;
use atlas_core::profiles::Profile;
use atlas_core::{ErrorCode, Store};
use std::sync::Mutex;

// The active policy is process-wide, so these tests run one at a time.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn store() -> (tempfile::TempDir, std::path::PathBuf, Store) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("atlas.sqlite3");
    let store = Store::create(&path).unwrap();
    (dir, path, store)
}

fn log(store: &Store) -> Vec<(String, String)> {
    store
        .plugin_activity(100)
        .unwrap()
        .entries
        .into_iter()
        .filter(|e| e.plugin_id == "infrawerf.policy")
        .map(|e| (e.action, e.detail))
        .collect()
}

#[test]
fn a_fresh_install_is_strict_and_loosens_nothing() {
    let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let (_d, _p, store) = store();
    store.policy_activate();
    let state = store.policy_state();
    assert_eq!(state.profile, "strict");
    assert_eq!(state.matches_profile.as_deref(), Some("strict"));
    assert_eq!(state.loosened_count, 0);
    assert!(
        state
            .entries
            .iter()
            .all(|e| !e.loosened && !e.changed_from_profile)
    );
    assert_eq!(*policy::current(), policy::Policy::strict());
    assert!(log(&store).is_empty());
}

#[test]
fn a_profile_changes_exactly_the_values_it_lists_and_is_logged() {
    let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let (_d, _p, store) = store();
    store.policy_set_profile(Profile::Balanced).unwrap();
    let state = store.policy_state();
    assert_eq!(state.profile, "balanced");
    let listed: Vec<String> = Profile::Balanced
        .policy()
        .loosened()
        .into_iter()
        .map(|l| l.setting)
        .collect();
    let shown: Vec<String> = state
        .entries
        .iter()
        .filter(|e| e.loosened)
        .map(|e| e.setting.clone())
        .collect();
    let mut a = listed.clone();
    let mut b = shown.clone();
    a.sort();
    b.sort();
    assert_eq!(a, b);
    assert!(state.entries.iter().all(|e| !e.changed_from_profile));
    assert_eq!(*policy::current(), Profile::Balanced.policy());
    assert_eq!(log(&store).len(), 1);
    assert!(log(&store)[0].1.starts_with("strict -> balanced"));
    store.policy_set_profile(Profile::Strict).unwrap();
    assert_eq!(*policy::current(), policy::Policy::strict());
}

#[test]
fn one_value_can_differ_from_its_profile_and_says_so() {
    let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let (_d, _p, store) = store();
    store.policy_set_value("schedule.min_minutes", "1").unwrap();
    let state = store.policy_state();
    assert_eq!(state.profile, "strict");
    assert_eq!(state.matches_profile, None);
    let changed: Vec<_> = state
        .entries
        .iter()
        .filter(|e| e.changed_from_profile)
        .collect();
    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0].setting, "schedule.min_minutes");
    assert_eq!(
        (changed[0].default.as_str(), changed[0].current.as_str()),
        ("5", "1")
    );
    assert_eq!(policy::current().schedule.min_minutes, 1);
    let entries = log(&store);
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0],
        (
            "set_policy_value".into(),
            "schedule.min_minutes: 5 -> 1".into()
        )
    );
    // Putting it back is another logged change; the same value again is not.
    store.policy_set_value("schedule.min_minutes", "1").unwrap();
    assert_eq!(log(&store).len(), 1);
    store.policy_set_value("schedule.min_minutes", "5").unwrap();
    assert_eq!(store.policy_state().loosened_count, 0);
    assert_eq!(log(&store).len(), 2);
}

#[test]
fn nonsense_and_unknown_settings_are_refused_and_change_nothing() {
    let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let (_d, _p, store) = store();
    for (setting, value) in [
        ("schedule.min_minutes", "0"),
        ("schedule.min_minutes", "\"soon\""),
        ("schedule.nope", "1"),
        ("nope", "1"),
        ("version", "2"),
        (
            "view.owner_level_connect_origins",
            "[\"http://plain.example\"]",
        ),
        ("schedule.min_minutes", "not json"),
    ] {
        let error = store.policy_set_value(setting, value).unwrap_err();
        assert_eq!(error.code, ErrorCode::InvalidInput, "{setting} {value}");
    }
    assert_eq!(store.policy_state().loosened_count, 0);
    assert!(log(&store).is_empty());
}

#[test]
fn the_choice_survives_a_restart_and_an_unreadable_record_is_strict() {
    let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let (dir, path, store) = store();
    store.policy_set_profile(Profile::Open).unwrap();
    store.policy_set_value("sandbox.host_calls", "300").unwrap();
    drop(store);
    let again = Store::open(&path).unwrap();
    again.policy_activate();
    assert_eq!(again.policy_state().profile, "open");
    assert_eq!(policy::current().sandbox.host_calls, 300);
    drop(again);
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute(
        "UPDATE policy_state SET policy_json='{\"version\":1,\"bogus\":1}'",
        [],
    )
    .unwrap();
    drop(db);
    let broken = Store::open(&path).unwrap();
    broken.policy_activate();
    assert_eq!(broken.policy_state().profile, "strict");
    assert_eq!(*policy::current(), policy::Policy::strict());
    drop(dir);
}
