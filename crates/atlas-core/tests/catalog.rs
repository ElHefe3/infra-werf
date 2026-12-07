//! The plugin store (T085–T086): a downloaded plugin must be exactly what
//! its signed catalog entry lists; catalogs, fetches and the update-check
//! schedule are kept and logged; a plugin from a catalog the owner added is
//! enabled Read-only the first time.
use atlas_core::catalog::*;
use atlas_core::plugin_host::*;
use atlas_core::plugin_install::*;
use atlas_core::*;
use std::path::PathBuf;

const PACK: &str = "org.example.host-basics";

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plugin-archives")
}
fn key(name: &str) -> String {
    std::fs::read_to_string(fixtures().join(name)).unwrap()
}
/// The signed test archive, read and checked as an install would.
fn prepared() -> Prepared {
    prepare(&InstallRequest {
        source: InstallSource::Archive {
            path: fixtures().join("good.zip").to_string_lossy().into_owned(),
        },
        expected_sha256: None,
        public_key: Some(key("author.pub")),
    })
    .unwrap()
}
/// The entry a catalog would list for it.
fn entry(prepared: &Prepared) -> CatalogEntry {
    let (capabilities, commands) = listing(&prepared.manifest);
    let manifest = prepared
        .files
        .iter()
        .find(|(path, _)| path == "infrawerf-plugin.json")
        .unwrap();
    CatalogEntry {
        id: prepared.manifest.id.clone(),
        name: prepared.manifest.name.clone(),
        description: String::new(),
        version: prepared.manifest.version.clone(),
        api_version: prepared.manifest.api_version,
        author: String::new(),
        license: String::new(),
        capabilities,
        commands,
        archive: "https://127.0.0.1/good.zip".into(),
        archive_sha256: prepared.archive_sha256.clone().unwrap(),
        manifest_sha256: sha256_hex(&manifest.1),
        key_id: prepared.signer_key_id.clone().unwrap(),
    }
}

#[test]
fn a_plugin_must_match_its_catalog_entry_in_every_listed_way() {
    let prepared = prepared();
    let good = entry(&prepared);
    check_entry(&prepared, &good).unwrap();
    let mut changes: Vec<(&str, CatalogEntry)> = Vec::new();
    let mut e = good.clone();
    e.archive_sha256 = "0".repeat(64);
    changes.push(("archive hash", e));
    let mut e = good.clone();
    e.key_id = "0000000000000000".into();
    changes.push(("signer", e));
    let mut e = good.clone();
    e.manifest_sha256 = "0".repeat(64);
    changes.push(("manifest hash", e));
    let mut e = good.clone();
    e.version = "9.9.9".into();
    changes.push(("version", e));
    let mut e = good.clone();
    e.id = "org.example.other".into();
    changes.push(("id", e));
    let mut e = good.clone();
    e.capabilities.pop();
    changes.push(("capabilities", e));
    let mut e = good.clone();
    e.commands[0].argv.push("--all".into());
    changes.push(("commands", e));
    for (what, changed) in changes {
        let problem = check_entry(&prepared, &changed).expect_err(what);
        assert_eq!(problem.code, InstallProblemCode::CatalogMismatch, "{what}");
    }
    // An archive installed without the catalog's key is not from the catalog.
    let mut unsigned = prepared.clone();
    unsigned.signer_key_id = None;
    assert_eq!(
        check_entry(&unsigned, &good).unwrap_err().code,
        InstallProblemCode::CatalogMismatch
    );
}

struct Fixture {
    _directory: tempfile::TempDir,
    plugins: PathBuf,
    store: Store,
}
fn fixture() -> Fixture {
    let directory = tempfile::tempdir().unwrap();
    let plugins = directory.path().join("plugins");
    std::fs::create_dir(&plugins).unwrap();
    let store = Store::create(&directory.path().join("atlas.sqlite3")).unwrap();
    Fixture {
        _directory: directory,
        plugins,
        store,
    }
}

#[test]
fn catalogs_are_added_fetched_logged_and_compared_with_what_is_installed() {
    let mut f = fixture();
    // The first-party catalog is built in (D077-2), with the owner's key,
    // and cannot be removed.
    let state = f.store.store_state(&f.plugins).unwrap();
    assert_eq!(state.sources.len(), 1);
    let builtin = &state.sources[0];
    assert!(builtin.builtin);
    assert_eq!(builtin.id, FIRST_PARTY_SOURCE);
    assert_eq!(builtin.url, FIRST_PARTY_URL);
    assert_eq!(builtin.key_id, "9D28377ACDE25041");
    assert_eq!(
        f.store
            .store_remove_source(FIRST_PARTY_SOURCE)
            .unwrap_err()
            .code,
        ErrorCode::NotFound
    );
    // Refused before anything is saved.
    let refused = f
        .store
        .store_add_source("http://127.0.0.1/index.json", &key("author.pub"))
        .unwrap();
    assert_eq!(refused.unwrap_err().code, InstallProblemCode::NotHttps);
    let refused = f
        .store
        .store_add_source("https://127.0.0.1/index.json", "not a key")
        .unwrap();
    assert_eq!(
        refused.unwrap_err().code,
        InstallProblemCode::InvalidPublicKey
    );
    let id = f
        .store
        .store_add_source("https://127.0.0.1/index.json", &key("author.pub"))
        .unwrap()
        .unwrap();
    let again = f
        .store
        .store_add_source("https://127.0.0.1/index.json", &key("author.pub"))
        .unwrap();
    assert_eq!(again.unwrap_err().code, InstallProblemCode::CatalogInvalid);

    let state = f.store.store_state(&f.plugins).unwrap();
    assert_eq!(state.sources.len(), 2, "the built-in catalog comes first");
    assert!(!state.sources[1].builtin);
    assert_eq!(state.sources[1].fetched_at, None);
    assert_eq!(
        state.check_every_hours, None,
        "update checks are off by default"
    );

    // A fetch that was refused keeps nothing and says why.
    let source = f
        .store
        .store_sources()
        .unwrap()
        .into_iter()
        .find(|s| s.id == id)
        .unwrap();
    f.store
        .store_save_fetch(
            &source,
            &Err(InstallProblem::new(
                InstallProblemCode::SignatureInvalid,
                "bad",
            )),
            false,
        )
        .unwrap();
    let state = f.store.store_state(&f.plugins).unwrap();
    assert_eq!(
        state.sources[1].problem.as_ref().unwrap().code,
        InstallProblemCode::SignatureInvalid
    );
    assert!(state.sources[1].plugins.is_empty());

    // A good fetch lists its plugins against what is installed.
    let prepared = prepared();
    let mut listed = entry(&prepared);
    listed.version = "9.0.0".into();
    let catalog = Catalog {
        catalog_version: 1,
        name: "Test catalog".into(),
        plugins: vec![listed],
    };
    f.store
        .store_save_fetch(&source, &Ok(catalog), true)
        .unwrap();
    let state = f.store.store_state(&f.plugins).unwrap();
    let shown = &state.sources[1];
    assert_eq!(shown.name.as_deref(), Some("Test catalog"));
    assert_eq!(shown.problem, None);
    assert_eq!(shown.plugins[0].installed_version, None);
    assert!(shown.plugins[0].supported);
    assert!(!shown.plugins[0].newer);

    f.store.plugin_publish(&f.plugins, &prepared).unwrap();
    let state = f.store.store_state(&f.plugins).unwrap();
    let shown = &state.sources[1].plugins[0];
    assert_eq!(
        shown.installed_version.as_deref(),
        Some(prepared.manifest.version.as_str())
    );
    assert!(shown.newer);
    assert!(shown.same_signer, "installed with this catalog's key");

    // Every fetch and catalog change is in the activity log.
    let actions: Vec<(String, ActivityOutcome)> = f
        .store
        .plugin_activity(50)
        .unwrap()
        .entries
        .into_iter()
        .filter(|e| e.plugin_name == STORE_LOG_NAME)
        .map(|e| (e.action, e.outcome))
        .collect();
    assert_eq!(
        actions,
        vec![
            (ACTION_FETCH.to_owned(), ActivityOutcome::Done),
            (ACTION_FETCH.to_owned(), ActivityOutcome::Refused),
            (ACTION_ADD_SOURCE.to_owned(), ActivityOutcome::Done),
        ]
    );
    let fetches: Vec<String> = f
        .store
        .plugin_activity(50)
        .unwrap()
        .entries
        .into_iter()
        .filter(|e| e.action == ACTION_FETCH)
        .map(|e| e.detail)
        .collect();
    assert_eq!(
        fetches,
        vec![
            "Scheduled check: https://127.0.0.1/index.json: 1 plugins".to_owned(),
            "https://127.0.0.1/index.json: signature_invalid".to_owned(),
        ]
    );
    let (found, listed) = f.store.store_entry(&id, PACK).unwrap().unwrap();
    assert_eq!(found.id, id);
    assert_eq!(listed.version, "9.0.0");
    f.store.store_remove_source(&id).unwrap();
    let left = f.store.store_state(&f.plugins).unwrap().sources;
    assert_eq!(left.len(), 1);
    assert!(left[0].builtin);
}

#[test]
fn a_plugin_from_an_added_catalog_is_enabled_read_only_the_first_time() {
    let mut f = fixture();
    let id = f
        .store
        .store_add_source("https://127.0.0.1/index.json", &key("author.pub"))
        .unwrap()
        .unwrap();
    let source = f
        .store
        .store_sources()
        .unwrap()
        .into_iter()
        .find(|s| s.id == id)
        .unwrap();
    f.store.plugin_publish(&f.plugins, &prepared()).unwrap();
    f.store.store_record_origin(PACK, &source).unwrap();
    let refused = f
        .store
        .plugin_enable(&f.plugins, PACK, TrustLevel::ConfirmChanges)
        .unwrap_err();
    assert_eq!(refused.code, ErrorCode::Denied);
    f.store
        .plugin_enable(&f.plugins, PACK, TrustLevel::ReadOnly)
        .unwrap();
    // Reviewed once: the owner may raise it now.
    f.store
        .plugin_enable(&f.plugins, PACK, TrustLevel::ConfirmChanges)
        .unwrap();
    // Installed again from the catalog: Read-only first again.
    f.store.store_record_origin(PACK, &source).unwrap();
    assert!(
        f.store
            .plugin_enable(&f.plugins, PACK, TrustLevel::TrustedAutomation)
            .is_err()
    );
}

#[test]
fn scheduled_update_checks_are_off_until_set_and_take_only_the_offered_intervals() {
    let mut f = fixture();
    assert!(!f.store.store_check_due().unwrap());
    assert!(f.store.store_set_schedule(Some(5)).is_err());
    f.store.store_set_schedule(Some(24)).unwrap();
    assert!(
        f.store.store_check_due().unwrap(),
        "never checked: due at once"
    );
    assert!(!f.store.store_check_due().unwrap(), "just checked");
    f.store.store_set_schedule(None).unwrap();
    assert!(!f.store.store_check_due().unwrap());
    let log = f.store.plugin_activity(10).unwrap().entries;
    assert_eq!(log[0].action, ACTION_CHECK_SCHEDULE);
    assert_eq!(log[0].detail, "off");
    assert_eq!(log[1].detail, "every 24 hours");
}

#[test]
fn removing_a_plugin_forgets_where_it_came_from() {
    let mut f = fixture();
    let id = f
        .store
        .store_add_source("https://127.0.0.1/index.json", &key("author.pub"))
        .unwrap()
        .unwrap();
    let source = f
        .store
        .store_sources()
        .unwrap()
        .into_iter()
        .find(|s| s.id == id)
        .unwrap();
    f.store.plugin_publish(&f.plugins, &prepared()).unwrap();
    f.store.store_record_origin(PACK, &source).unwrap();
    assert_eq!(f.store.store_origin(PACK).unwrap(), Some((id, false)));
    let folder = f.store.plugins_state(&f.plugins).unwrap().plugins[0]
        .folder
        .clone();
    f.store.plugin_remove(&f.plugins, &folder).unwrap();
    assert_eq!(f.store.store_origin(PACK).unwrap(), None);
}
