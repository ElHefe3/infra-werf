//! T084 acceptance against the real first-party catalog on GitHub.
//!
//! These tests use the network, so they are ignored by default. Run them with
//! `cargo test -p atlas-core --test first_party_live -- --ignored`.
//!
//! - Every plugin the built-in catalog lists installs through the store's own
//!   path: download from the listed address, check against the entry's
//!   SHA-256 and the built-in key, check the entry, then publish.
//! - A changed archive and a changed catalog are both refused.
use atlas_core::catalog::*;
use atlas_core::plugin_install::*;
use atlas_core::*;

fn download(url: &str) -> Vec<u8> {
    ureq::get(url)
        .call()
        .unwrap_or_else(|e| panic!("{url}: {e}"))
        .body_mut()
        .with_config()
        .limit(16 * 1024 * 1024)
        .read_to_vec()
        .unwrap()
}

fn live_catalog() -> (String, String, Catalog) {
    let (url, key) = first_party().expect("a first-party key is built in");
    assert_eq!(url, FIRST_PARTY_URL, "no test override may be set");
    let catalog = fetch_catalog(&url, &key).expect("the live catalog verifies");
    (url, key, catalog)
}

#[test]
#[ignore = "uses the network"]
fn every_first_party_plugin_installs_from_its_published_address() {
    let (_, key, catalog) = live_catalog();
    let (_, key_id) = public_key(&key).unwrap();
    assert!(!catalog.plugins.is_empty());

    let directory = tempfile::tempdir().unwrap();
    let plugins = directory.path().join("plugins");
    std::fs::create_dir(&plugins).unwrap();
    let mut store = Store::create(&directory.path().join("atlas.sqlite3")).unwrap();
    let source = store
        .store_sources()
        .unwrap()
        .into_iter()
        .find(|s| s.id == FIRST_PARTY_SOURCE)
        .expect("the built-in catalog is listed");
    store
        .store_save_fetch(&source, &Ok(catalog.clone()), false)
        .unwrap();

    for entry in &catalog.plugins {
        assert_eq!(entry.key_id, key_id, "{}", entry.id);
        let prepared = prepare(&InstallRequest {
            source: InstallSource::Address {
                url: entry.archive.clone(),
            },
            expected_sha256: Some(entry.archive_sha256.clone()),
            public_key: Some(source.key.clone()),
        })
        .unwrap_or_else(|p| panic!("{}: {p:?}", entry.id));
        check_entry(&prepared, entry).unwrap_or_else(|p| panic!("{}: {p:?}", entry.id));
        let report = store.plugin_publish(&plugins, &prepared).unwrap();
        assert!(
            report.problem.is_none(),
            "{}: {:?}",
            entry.id,
            report.problem
        );
        store.store_record_origin(&entry.id, &source).unwrap();
        assert_eq!(store.store_signer(&entry.id).unwrap(), Some(key_id.clone()));
    }

    let state = store.store_state(&plugins).unwrap();
    let shown = &state.sources[0];
    assert!(shown.builtin);
    for listed in &shown.plugins {
        assert_eq!(
            listed.installed_version.as_deref(),
            Some(listed.entry.version.as_str()),
            "{}",
            listed.entry.id
        );
        assert!(listed.same_signer);
        assert!(!listed.newer);
    }
    let installed = store.plugins_state(&plugins).unwrap().plugins;
    assert_eq!(installed.len(), catalog.plugins.len());
}

#[test]
#[ignore = "uses the network"]
fn a_changed_archive_is_refused() {
    let (_, key, catalog) = live_catalog();
    let directory = tempfile::tempdir().unwrap();
    for entry in &catalog.plugins {
        let mut bytes = download(&entry.archive);
        let signature = download(&format!("{}.minisig", entry.archive));
        // One byte changed in the middle of the archive.
        let middle = bytes.len() / 2;
        bytes[middle] ^= 0x01;
        let name = entry.archive.rsplit('/').next().unwrap();
        let path = directory.path().join(name);
        std::fs::write(&path, &bytes).unwrap();
        std::fs::write(directory.path().join(format!("{name}.minisig")), &signature).unwrap();

        // Against the catalog's hash.
        let refused = prepare(&InstallRequest {
            source: InstallSource::Archive {
                path: path.to_string_lossy().into_owned(),
            },
            expected_sha256: Some(entry.archive_sha256.clone()),
            public_key: Some(key.clone()),
        })
        .expect_err(&entry.id);
        assert_eq!(
            refused.code,
            InstallProblemCode::HashMismatch,
            "{}",
            entry.id
        );

        // And against the signature alone, had the hash been changed too.
        let refused = verify_signature(&bytes, Some(&signature), &key).expect_err(&entry.id);
        assert_eq!(
            refused.code,
            InstallProblemCode::SignatureInvalid,
            "{}",
            entry.id
        );
    }
}

#[test]
#[ignore = "uses the network"]
fn a_changed_catalog_is_refused() {
    let (url, key, catalog) = live_catalog();
    let bytes = download(&url);
    let signature = download(&format!("{url}.minisig"));
    verify_signature(&bytes, Some(&signature), &key).expect("the live catalog verifies");

    // Someone swaps an archive address for their own.
    let text = String::from_utf8(bytes).unwrap();
    let first = &catalog.plugins[0].archive;
    assert!(text.contains(first.as_str()));
    let changed = text.replacen(first.as_str(), "https://example.invalid/plugin.zip", 1);
    let refused = verify_signature(changed.as_bytes(), Some(&signature), &key).unwrap_err();
    assert_eq!(refused.code, InstallProblemCode::SignatureInvalid);

    // Another key cannot vouch for the real catalog either.
    let other = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
    assert!(verify_signature(text.as_bytes(), Some(&signature), other).is_err());
}
