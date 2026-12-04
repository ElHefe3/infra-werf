//! The layered settings store (T073): person, then workspace, then default;
//! a workspace lock; the source of every reading; and persistence.
use atlas_core::settings::{BUILT_IN, OWNER, SettingLayer, SettingValue};
use atlas_core::{ErrorCode, Store};

fn store() -> (tempfile::TempDir, std::path::PathBuf, Store) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("atlas.sqlite3");
    let store = Store::create(&path).unwrap();
    (dir, path, store)
}

const PAGE: &str = "activity.page_size";
const LABELS: &str = "map.show_labels";

#[test]
fn a_fresh_install_reads_the_defaults_and_says_so() {
    let (_d, _p, store) = store();
    for reading in store.settings().unwrap() {
        assert_eq!(reading.layer, SettingLayer::Default, "{}", reading.key);
        assert!(!reading.locked);
    }
    assert_eq!(store.setting(PAGE).unwrap().value, SettingValue::Int(100));
}

#[test]
fn resolution_is_person_then_workspace_then_default() {
    let (_d, _p, mut store) = store();
    store
        .set_workspace_setting(BUILT_IN, "owner", PAGE, &SettingValue::Int(50), false)
        .unwrap();
    let reading = store.setting(PAGE).unwrap();
    assert_eq!(
        (reading.value, reading.layer),
        (SettingValue::Int(50), SettingLayer::Workspace)
    );
    store
        .set_person_setting(BUILT_IN, OWNER, PAGE, &SettingValue::Int(20))
        .unwrap();
    let reading = store.setting(PAGE).unwrap();
    assert_eq!(
        (reading.value, reading.layer),
        (SettingValue::Int(20), SettingLayer::Person)
    );
    // Another person still sees the workspace value.
    let other = store.setting_for(BUILT_IN, "guest", PAGE).unwrap();
    assert_eq!(
        (other.value, other.layer),
        (SettingValue::Int(50), SettingLayer::Workspace)
    );
    store.clear_person_setting(BUILT_IN, OWNER, PAGE).unwrap();
    assert_eq!(store.setting(PAGE).unwrap().layer, SettingLayer::Workspace);
    store.clear_workspace_setting(BUILT_IN, PAGE).unwrap();
    assert_eq!(store.setting(PAGE).unwrap().layer, SettingLayer::Default);
}

#[test]
fn a_workspace_lock_beats_the_person_and_refuses_new_personal_values() {
    let (_d, _p, mut store) = store();
    store
        .set_person_setting(BUILT_IN, OWNER, PAGE, &SettingValue::Int(20))
        .unwrap();
    store
        .set_workspace_setting(BUILT_IN, "owner", PAGE, &SettingValue::Int(50), true)
        .unwrap();
    let reading = store.setting(PAGE).unwrap();
    assert_eq!(
        (reading.value.clone(), reading.layer),
        (SettingValue::Int(50), SettingLayer::Workspace)
    );
    assert!(reading.locked);
    let refused = store
        .set_person_setting(BUILT_IN, OWNER, PAGE, &SettingValue::Int(10))
        .unwrap_err();
    assert_eq!(refused.code, ErrorCode::Denied);
    // Unlocking brings the person's earlier choice back.
    store
        .set_workspace_setting(BUILT_IN, "owner", PAGE, &SettingValue::Int(50), false)
        .unwrap();
    assert_eq!(store.setting(PAGE).unwrap().value, SettingValue::Int(20));
}

#[test]
fn only_a_lockable_setting_can_be_locked_and_types_are_checked() {
    let (_d, _p, mut store) = store();
    let refused = store
        .set_workspace_setting(BUILT_IN, "owner", LABELS, &SettingValue::Bool(false), true)
        .unwrap_err();
    assert_eq!(refused.code, ErrorCode::Denied);
    let wrong = store
        .set_person_setting(BUILT_IN, OWNER, LABELS, &SettingValue::Int(1))
        .unwrap_err();
    assert_eq!(wrong.code, ErrorCode::InvalidInput);
    let unknown = store
        .set_person_setting(BUILT_IN, OWNER, "nope", &SettingValue::Bool(true))
        .unwrap_err();
    assert_eq!(unknown.code, ErrorCode::NotFound);
    let anonymous = store
        .set_workspace_setting(BUILT_IN, " ", PAGE, &SettingValue::Int(5), false)
        .unwrap_err();
    assert_eq!(anonymous.code, ErrorCode::InvalidInput);
}

#[test]
fn a_workspace_change_names_who_made_it() {
    let (_d, _p, mut store) = store();
    assert_eq!(store.workspace_setting_actor(PAGE).unwrap(), None);
    store
        .set_workspace_setting(BUILT_IN, "alex", PAGE, &SettingValue::Int(30), false)
        .unwrap();
    assert_eq!(
        store.workspace_setting_actor(PAGE).unwrap().as_deref(),
        Some("alex")
    );
}

#[test]
fn settings_survive_a_backup_copy_and_reopen() {
    let (dir, path, mut store) = store();
    store
        .set_workspace_setting(BUILT_IN, "owner", PAGE, &SettingValue::Int(50), true)
        .unwrap();
    store
        .set_person_setting(BUILT_IN, OWNER, LABELS, &SettingValue::Bool(false))
        .unwrap();
    // The backup is an SQLite online copy of the whole workspace file.
    drop(store);
    let copy = dir.path().join("restored.sqlite3");
    {
        let src = rusqlite::Connection::open(&path).unwrap();
        src.execute("VACUUM INTO ?", [copy.to_str().unwrap()])
            .unwrap();
    }
    let restored = Store::open(&copy).unwrap();
    let page = restored.setting(PAGE).unwrap();
    assert_eq!(
        (page.value, page.layer, page.locked),
        (SettingValue::Int(50), SettingLayer::Workspace, true)
    );
    let labels = restored.setting(LABELS).unwrap();
    assert_eq!(
        (labels.value, labels.layer),
        (SettingValue::Bool(false), SettingLayer::Person)
    );
}

#[test]
fn a_stored_value_of_the_wrong_type_is_ignored_not_trusted() {
    let (_d, path, store) = store();
    drop(store);
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute(
            "INSERT INTO setting_person(person,key,value,changed_at) VALUES('owner','activity.page_size','\"many\"','x')",
            [],
        )
        .unwrap();
    let store = Store::open(&path).unwrap();
    assert_eq!(store.setting(PAGE).unwrap().layer, SettingLayer::Default);
}
