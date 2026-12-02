//! Shared-setting sync (T074) against the stand-in server: queue, states,
//! server wins, and the actor on every change.
use atlas_core::Store;
use atlas_core::settings::{BUILT_IN, SettingLayer, SettingValue};
use atlas_core::sync::{ChangeState, StandInServer, WorkspaceSync};

const PAGE: &str = "activity.page_size";

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::create(&dir.path().join("atlas.sqlite3")).unwrap();
    (dir, store)
}

fn change(store: &mut Store, actor: &str, value: i32) {
    store
        .set_workspace_setting(BUILT_IN, actor, PAGE, &SettingValue::Int(value), false)
        .unwrap();
}

#[test]
fn with_no_server_the_app_works_and_a_shared_change_is_not_yet_shared() {
    let (_d, mut store) = store();
    assert_eq!(store.sync_status().unwrap().state, WorkspaceSync::LocalOnly);
    change(&mut store, "owner", 50);
    // The local value is in force straight away.
    assert_eq!(store.setting(PAGE).unwrap().value, SettingValue::Int(50));
    let status = store.sync_status().unwrap();
    assert_eq!(status.state, WorkspaceSync::NotYetShared);
    assert_eq!(status.queued, 1);
    assert_eq!(status.changes[0].state, ChangeState::Queued);
}

#[test]
fn an_unreachable_server_leaves_changes_queued_and_the_workspace_offline() {
    let (_d, mut store) = store();
    store.sync_attach(Some("lab-server")).unwrap();
    change(&mut store, "owner", 50);
    change(&mut store, "owner", 60);
    let mut server = StandInServer::default();
    let status = store.sync_pass(BUILT_IN, &mut server).unwrap();
    assert_eq!((status.state, status.queued), (WorkspaceSync::Offline, 2));
    assert!(server.seen.is_empty());
    // Back online: both go, in order, and nothing was lost.
    server.online = true;
    let status = store.sync_pass(BUILT_IN, &mut server).unwrap();
    assert_eq!((status.state, status.queued), (WorkspaceSync::Shared, 0));
    assert_eq!(server.values[PAGE].0, Some(SettingValue::Int(60)));
    assert_eq!(server.seen.len(), 2);
}

#[test]
fn a_rejected_change_keeps_the_local_value_and_shows_out_of_sync_until_dismissed() {
    let (_d, mut store) = store();
    store.sync_attach(Some("lab-server")).unwrap();
    change(&mut store, "alex", 50);
    let mut server = StandInServer::online();
    server.refuse_keys.push(PAGE.into());
    let status = store.sync_pass(BUILT_IN, &mut server).unwrap();
    assert_eq!(status.state, WorkspaceSync::OutOfSync);
    assert_eq!(status.changes[0].state, ChangeState::Rejected);
    assert_eq!(store.setting(PAGE).unwrap().value, SettingValue::Int(50));
    store.sync_dismiss(&status.changes[0].id).unwrap();
    assert_eq!(store.sync_status().unwrap().state, WorkspaceSync::Shared);
}

#[test]
fn when_the_server_holds_a_different_value_the_server_wins() {
    let (_d, mut store) = store();
    store.sync_attach(Some("lab-server")).unwrap();
    change(&mut store, "alex", 50);
    let mut server = StandInServer::online();
    server.hold(PAGE, SettingValue::Int(25), true);
    let status = store.sync_pass(BUILT_IN, &mut server).unwrap();
    assert_eq!(status.state, WorkspaceSync::OutOfSync);
    assert_eq!(status.changes[0].state, ChangeState::Replaced);
    let reading = store.setting(PAGE).unwrap();
    assert_eq!(
        (reading.value, reading.layer, reading.locked),
        (SettingValue::Int(25), SettingLayer::Workspace, true)
    );
    // The replacement is not queued again.
    assert_eq!(status.queued, 0);
}

#[test]
fn every_change_carries_who_made_it_and_a_retry_is_not_applied_twice() {
    let (_d, mut store) = store();
    store.sync_attach(Some("lab-server")).unwrap();
    change(&mut store, "alex", 50);
    let status = store.sync_status().unwrap();
    assert_eq!(status.changes[0].actor, "alex");
    // A blank actor never reaches the queue.
    assert!(
        store
            .set_workspace_setting(BUILT_IN, "  ", PAGE, &SettingValue::Int(5), false)
            .is_err()
    );
    assert_eq!(store.sync_status().unwrap().changes.len(), 1);
    let mut server = StandInServer::online();
    store.sync_pass(BUILT_IN, &mut server).unwrap();
    let id = status.changes[0].id.clone();
    use atlas_core::sync::{Change, SyncServer};
    let again = Change {
        id,
        key: PAGE.into(),
        value: Some(SettingValue::Int(50)),
        locked: false,
        actor: "alex".into(),
        made_at: String::new(),
    };
    let first = server.values[PAGE].2;
    server.submit(&again).unwrap();
    assert_eq!(server.values[PAGE].2, first);
}

#[test]
fn removing_a_workspace_value_is_shared_too_and_the_queue_survives_a_reopen() {
    let (dir, mut store) = store();
    store.sync_attach(Some("lab-server")).unwrap();
    change(&mut store, "alex", 50);
    store.clear_workspace_setting(BUILT_IN, PAGE).unwrap();
    assert_eq!(store.sync_status().unwrap().queued, 2);
    drop(store);
    let mut store = Store::open(&dir.path().join("atlas.sqlite3")).unwrap();
    assert_eq!(store.sync_status().unwrap().queued, 2);
    let mut server = StandInServer::online();
    store.sync_pass(BUILT_IN, &mut server).unwrap();
    assert_eq!(server.values[PAGE].0, None);
}
