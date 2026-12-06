# Plugin catalogs

A catalog lists plugins that InfraWerf's **Plugin store** (Settings → Plugin store) can install and update. It is one file, `index.json`, with a [minisign](https://jedisct1.github.io/minisign/) signature beside it at the same address plus `.minisig`. Installing from a catalog is the [install from an address](install.md) with two checks added; nothing a catalog says is trusted unless its signature is by the key the owner chose.

## Where catalogs come from

- **The first-party catalog** is built in, with its public key: `https://raw.githubusercontent.com/ElHefe3/infrawerf-plugins/main/catalog/index.json`. Until that key is published, no catalog is built in.
- **Other catalogs** are added by the owner with an address and the author's minisign public key. A plugin from such a catalog can be enabled only Read-only the first time; after that, the owner may give it more trust.

A catalog is fetched only when the owner presses **Refresh** or **Check for updates**, or on the schedule the owner chose (off by default; every 6 hours, every day or every week). Every fetch, refused or not, is in Plugin activity. A scheduled check only fetches catalogs; it never installs or updates anything.

## Format (version 1)

```json
{
  "catalog_version": 1,
  "name": "InfraWerf first-party plugins",
  "plugins": [
    {
      "id": "lab.homelab.updates",
      "name": "Updates",
      "description": "Pending updates, security fixes …",
      "version": "1.1.0",
      "api_version": 3,
      "author": "Homelab",
      "license": "MIT",
      "capabilities": ["read_saved_state", "ssh_session", "run_approved_command"],
      "commands": [{ "id": "pending-updates", "argv": ["checkupdates", "--nocolor"] }],
      "archive": "https://github.com/ElHefe3/infrawerf-plugins/releases/download/updates-v1.1.0/infrawerf-updates-1.1.0.zip",
      "archive_sha256": "64 lower-case hexadecimal digits",
      "manifest_sha256": "64 lower-case hexadecimal digits",
      "key_id": "the minisign key ID that signed the archive"
    }
  ]
}
```

| Field | Rule |
| --- | --- |
| `catalog_version` | `1`. A catalog in another format is refused. |
| `name` | 1–100 characters. |
| `plugins` | At most 200 entries; each `id` once. No other fields are allowed, here or in an entry. |
| `id`, `name`, `version` | As in the plugin's manifest. |
| `api_version` | The plugin API version the plugin needs. An entry newer than this InfraWerf supports is shown but cannot be installed. |
| `capabilities` | The manifest's `capabilities`, in order. |
| `commands` | For each contribution with a `command`, in order: its `id` and `argv`. Shown to the owner before anything is downloaded. |
| `archive` | An `https://` address of a `.zip` or `.tar.gz`; its signature is the same address plus `.minisig`. |
| `archive_sha256` | SHA-256 of the archive. |
| `manifest_sha256` | SHA-256 of the archive's `infrawerf-plugin.json`. |
| `key_id` | Must be the catalog's own key: every archive is signed by the key that signed the catalog. |

The catalog is at most 1 MiB; its signature at most 4 KiB. Fetching follows the install rules: `https://` only, no redirect to `http://`, 30 seconds.

## What InfraWerf checks

When the catalog is fetched: its signature by the owner's chosen key, then every rule above. A refused fetch keeps what the catalog listed before, with the reason beside it.

When a plugin is installed or updated from it, the archive must:

1. have the entry's `archive_sha256` (`hash_mismatch` otherwise);
2. carry a valid signature by the catalog's key (`signature_missing`, `signature_invalid`);
3. pass every [install check](install.md);
4. hold a manifest whose SHA-256, ID, version, API version, capabilities and commands are the ones the entry lists (`catalog_mismatch`).

Then it is today's install: the plugin arrives switched off for the owner to review. An update is today's [reviewed update](install.md): anything new it asks for switches the plugin off until reviewed. An update from the store is refused (`different_signer`) unless the installed version was verified with the same key; it can still be updated by hand from the plugin's page.

## Publishing a catalog

The first-party catalog is built by `scripts/catalog.py` in the `infrawerf-plugins` repository, which refuses an archive that is unsigned, signed by another key, or different from its source. Signing is done on the author's own PC with `minisign -Sm`; no key is ever needed in CI. See that repository's `catalog/README.md`.
