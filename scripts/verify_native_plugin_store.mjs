// Actual Windows Tauri/WebView2 proof for the plugin store (S22/F36,
// T085–T086), against a loopback HTTPS store (scripts/plugin_store_fixture.py)
// with a throwaway CA trusted only by this InfraWerf process and TEST signing
// keys that sign nothing else. The "built-in" catalog is the fixture's, set
// through ATLAS_FIRST_PARTY_CATALOG; no real catalog is contacted.
import { chromium, expect } from '@playwright/test';
import { spawn } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { mkdir, readdir, readFile, writeFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import path from 'node:path';

const root = process.cwd();
const directory = path.join(root, '.tools', `native-plugin-store-proof-${randomUUID()}`);
await mkdir(directory, { recursive: false });
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
const plugins = path.join(directory, 'plugins');
await mkdir(plugins);
const folders = async () => (await readdir(plugins)).sort();
const PACK = 'org.example.host-basics', MAP = 'org.example.homelab-map';
const AUTHOR = 'BAEDC8198EBE6C24';

const fixture = spawn(path.join(root, '.tools/ssh-fixture-venv/Scripts/python.exe'), ['scripts/plugin_store_fixture.py', path.join(directory, 'store')], { cwd: root, windowsHide: true, stdio: ['pipe', 'pipe', 'pipe'] });
const lines = createInterface({ input: fixture.stdout });
const fixtureLines = [];
let waiting = null;
lines.on('line', line => { if (waiting) { const resolve = waiting; waiting = null; resolve(line); } else fixtureLines.push(line); });
const nextLine = () => fixtureLines.length ? Promise.resolve(fixtureLines.shift()) : new Promise(resolve => { waiting = resolve; });
let diagnostic = '';
fixture.stderr.on('data', data => { diagnostic += data.toString().slice(0, 2000); });
const store = await Promise.race([nextLine().then(JSON.parse), delay(30000).then(() => { throw new Error(`Store fixture startup failed: ${diagnostic}`); })]);
const base = `https://127.0.0.1:${store.port}`;
const keyLine = async file => (await readFile(file, 'utf8')).trim().split('\n').at(-1).trim();
const database = path.join(directory, 'native.sqlite3');
const { ATLAS_LEGACY_DB, ATLAS_REPORTS_DIR, ...environment } = process.env;
let app, browser, page;
const pageErrors = [];
async function launch() {
  app = spawn(process.env.ATLAS_DESKTOP_BINARY ? path.resolve(process.env.ATLAS_DESKTOP_BINARY) : path.join(root, 'target/debug/atlas-native.exe'), [], {
    cwd: root, windowsHide: true,
    env: { ...environment, ATLAS_NATIVE_DB: database, ATLAS_PLUGINS_DIR: plugins, ATLAS_PLUGIN_TEST_CA: store.ca, ATLAS_FIRST_PARTY_CATALOG: `${base}/first/index.json|${store.author}`, WEBVIEW2_USER_DATA_FOLDER: path.join(directory, 'webview'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=9241 --remote-debugging-address=127.0.0.1' },
    stdio: 'ignore',
  });
  for (let i = 0; i < 100; i++) {
    if (app.exitCode !== null) throw new Error('Native app exited during startup');
    try { if ((await fetch('http://127.0.0.1:9241/json/version')).ok) break; } catch {}
    await delay(200);
  }
  // The debugging port can answer before it accepts a connection; retry briefly.
  for (let attempt = 1; ; attempt++) {
    try { browser = await chromium.connectOverCDP('http://127.0.0.1:9241'); break; }
    catch (error) { if (attempt >= 30 || app.exitCode !== null) throw error; await delay(500); }
  }
  page = browser.contexts()[0].pages()[0];
  page.setDefaultTimeout(15000);
  await page.waitForLoadState('domcontentloaded');
  page.on('pageerror', error => pageErrors.push(error.message));
  await expect(page.getByRole('button', { name: 'Quit InfraWerf' })).toBeVisible({ timeout: 30000 });
  await expect(page.locator('.loading-state')).toHaveCount(0, { timeout: 30000 });
}
async function quit() {
  await page.getByRole('button', { name: 'Quit InfraWerf' }).click();
  await expect.poll(() => app.exitCode, { timeout: 15000 }).not.toBe(null);
  await browser.close().catch(() => {});
}
const invoke = (name, args) => page.evaluate(({ name, args }) => window.__TAURI_INTERNALS__.invoke(name, args), { name, args });
const fetches = async () => (await invoke('plugin_activity', { limit: 500 })).entries.filter(e => e.action === 'fetch_catalog');
const results = [];
try {
  await launch();
  const nav = page.getByRole('navigation', { name: 'Main navigation' });
  await nav.getByRole('button', { name: 'Settings', exact: true }).click();
  const pages = page.getByRole('navigation', { name: 'Settings pages' });
  await pages.getByRole('button', { name: 'Plugin store', exact: true }).click();
  const section = page.getByRole('region', { name: 'Plugin store', exact: true });

  // 1. The built-in catalog is listed and nothing was fetched at start-up.
  const builtin = section.getByRole('region', { name: `Catalog ${base}/first/index.json` });
  await expect(builtin).toContainText('Built in');
  await expect(builtin).toContainText('Not fetched yet. Press Refresh to fetch and check it.');
  await expect(builtin).toContainText(AUTHOR);
  await expect(section.getByLabel('Scheduled update checks')).toHaveValue('');
  expect(await fetches()).toEqual([]);
  results.push('the built-in catalog was listed with its key ID and "Not fetched yet"; nothing was fetched at start-up and scheduled checks were off');

  // 1b. Scheduled checks: on when chosen, never checked before, so due at the next poll (at most a minute).
  await section.getByLabel('Scheduled update checks').selectOption('6');
  await expect(section.getByRole('status')).toHaveText('Catalogs will be checked every 6 hours.');
  await expect.poll(async () => (await fetches()).map(e => [e.outcome, e.detail]), { timeout: 90000, intervals: [2000] })
    .toEqual([['done', `Scheduled check: ${base}/first/index.json: 1 plugins`]]);
  await section.getByLabel('Scheduled update checks').selectOption('');
  await expect(section.getByRole('status')).toHaveText('Scheduled update checks are off.');
  expect((await invoke('store_state')).check_every_hours).toBe(null);
  results.push('choosing "Every 6 hours" fetched the built-in catalog on schedule within a minute, logged as a scheduled check; turning it off again was logged too');

  // 2. Refresh: what each plugin runs is shown before anything is downloaded.
  const named = section.getByRole('region', { name: 'Catalog Test first-party plugins' });
  await named.getByRole('button', { name: 'Refresh Test first-party plugins' }).click();
  await expect(section.getByRole('status')).toHaveText('Test first-party plugins fetched and checked.', { timeout: 30000 });
  const first = section.getByRole('region', { name: 'Catalog Test first-party plugins' });
  await expect(first).toContainText('Fetched and checked');
  const basics = first.getByRole('listitem', { name: 'Host basics from Test first-party plugins' });
  await expect(basics).toContainText('Not installed');
  const commands = basics.getByRole('list', { name: 'Commands Host basics runs' });
  for (const command of ['df -P -k', 'uname -r', 'systemctl is-system-running', 'systemctl is-active {unit}']) await expect(commands).toContainText(command);
  await expect(basics).toContainText('ssh_session');
  expect(await folders()).toEqual([]);
  await page.screenshot({ path: path.join(directory, 'store-catalog.png') });
  results.push('Refresh fetched and checked the signed built-in catalog; Host basics showed its four commands and capabilities before anything was downloaded');

  // 3. Tampered catalogs and entries are refused with the reason, and leave nothing.
  for (const [where, code] of [['bad-sig', 'signature_invalid'], ['bad-hash', 'hash_mismatch'], ['bad-manifest', 'catalog_mismatch']]) {
    const added = await invoke('store_add_source', { url: `${base}/${where}/index.json`, publicKey: await keyLine(store.author) });
    expect(added.problem).toBe(null);
    const id = added.state.sources.find(s => s.url.includes(where)).id;
    const state = await invoke('store_refresh', { sourceId: id });
    const source = state.sources.find(s => s.id === id);
    if (code === 'signature_invalid') { expect(source.problem.code).toBe(code); expect(source.plugins).toEqual([]); }
    else {
      expect(source.problem).toBe(null);
      const report = await invoke('store_install', { sourceId: id, pluginId: PACK });
      expect(report.problem?.code).toBe(code);
      expect(await folders()).toEqual([]);
    }
    if (where === 'bad-sig') {
      await pages.getByRole('button', { name: 'Plugins', exact: true }).click();
      await pages.getByRole('button', { name: 'Plugin store', exact: true }).click();
      await expect(section.getByRole('region', { name: `Catalog ${base}/bad-sig/index.json` })).toContainText("The last fetch was refused: The catalog's signature does not match its key.");
      // Refresh in the page reports the refusal, not a success.
      await section.getByRole('button', { name: `Refresh ${base}/bad-sig/index.json` }).click();
      await expect(section.getByRole('alert')).toContainText(`${base}/bad-sig/index.json was not updated: The catalog's signature does not match its key.`, { timeout: 30000 });
      await expect(section.getByRole('status')).toHaveCount(0);
    }
    await invoke('store_remove_source', { sourceId: id });
  }
  results.push('a catalog whose signature does not match was refused and listed nothing; an entry with another archive SHA-256 was refused (hash_mismatch) and one listing a command the plugin lacks was refused (catalog_mismatch), each leaving the plugins folder empty; Refresh in the page said the bad-signature catalog was not updated instead of claiming success');

  // 4. Install from the built-in catalog: disabled, signed, recorded like any install.
  await pages.getByRole('button', { name: 'Plugins', exact: true }).click();
  await pages.getByRole('button', { name: 'Plugin store', exact: true }).click();
  await basics.getByRole('button', { name: 'Install Host basics' }).click();
  await expect(section.getByRole('status')).toHaveText('Host basics 1.0.0 installed. It is disabled: review and enable it under Plugins.', { timeout: 30000 });
  await expect(basics).toContainText('Installed: 1.0.0');
  let state = await invoke('plugins_state');
  let pack = state.plugins.find(p => p.id === PACK);
  expect([pack.status, pack.trust, pack.grants, pack.install.source_kind, pack.install.source, pack.install.signer_key_id, pack.read_only_first])
    .toEqual(['disabled', null, [], 'address', `${base}/a/host-basics-1.0.0.zip`, AUTHOR, false]);
  results.push(`Install downloaded ${base}/a/host-basics-1.0.0.zip, checked its SHA-256, signature (key ${AUTHOR}) and manifest against the catalog, and left it disabled with no permissions, recorded as a download like a hand-installed plugin`);

  // 5. A catalog the owner adds: Read-only only at the first enable.
  const form = section.getByRole('form', { name: 'Add a catalog' });
  await form.getByLabel('Catalog address').fill(`${base}/third/index.json`);
  await form.getByLabel('Catalog public key').fill(await keyLine(store.other));
  await form.getByRole('button', { name: 'Add catalog' }).click();
  await expect(section.getByRole('status')).toHaveText('Catalog added. Press Refresh to fetch it.');
  await section.getByRole('button', { name: `Refresh ${base}/third/index.json` }).click();
  await expect(section.getByRole('status')).toHaveText('A third-party catalog fetched and checked.', { timeout: 30000 });
  const third = section.getByRole('region', { name: 'Catalog A third-party catalog' });
  const otherBasics = third.getByRole('listitem', { name: 'Host basics from A third-party catalog' });
  await expect(otherBasics).toContainText('Installed: 1.0.0 · newer version here');
  await expect(otherBasics).toContainText("was not signed by this catalog's key");
  await expect(otherBasics.getByRole('button', { name: 'Check update of Host basics' })).toHaveCount(0);
  const refusedUpdate = await invoke('store_update_check', { sourceId: (await invoke('store_state')).sources.find(s => s.url.includes('third')).id, pluginId: PACK });
  expect(refusedUpdate.problem.code).toBe('different_signer');
  await third.getByRole('button', { name: 'Install Homelab map' }).click();
  await expect(section.getByRole('status')).toHaveText('Homelab map 1.0.0 installed. It is disabled: review and enable it under Plugins.', { timeout: 30000 });
  expect(await folders()).toEqual([MAP, PACK]);
  await pages.getByRole('button', { name: 'Plugins', exact: true }).click();
  const pluginsSection = page.getByRole('region', { name: 'Plugins', exact: true });
  await pluginsSection.getByRole('button', { name: 'Configure Homelab map', exact: true }).click();
  const mapPage = page.getByRole('region', { name: 'Homelab map plugin', exact: true });
  await expect(mapPage).toContainText('Installed from a catalog you added: the first time, it can be enabled Read-only only.');
  await expect(mapPage.locator(`input[name="trust-${MAP}"]`)).toHaveCount(1);
  await expect(mapPage.locator(`input[name="trust-${MAP}"]`)).toHaveValue('read_only');
  await page.screenshot({ path: path.join(directory, 'third-party-read-only.png') });
  const denied = await page.evaluate(({ id }) => window.__TAURI_INTERNALS__.invoke('plugin_enable', { pluginId: id, trust: 'confirm_changes' }).then(() => 'enabled', error => error.code ?? String(error)), { id: MAP });
  expect(denied).toBe('denied');
  await mapPage.locator(`input[name="trust-${MAP}"]`).check();
  await mapPage.getByRole('button', { name: 'Enable plugin' }).click();
  await expect(pluginsSection.getByRole('status')).toContainText('Homelab map enabled: Read-only.');
  expect((await invoke('plugins_state')).plugins.find(p => p.id === MAP).read_only_first).toBe(false);
  results.push('an added catalog (another key) installed Homelab map disabled; its page offered only Read-only for the first enable and the core refused confirm_changes (denied); its newer Host basics 1.2.0 signed by another key had no update button and was refused (different_signer)');

  // 6. Check for updates, then the reviewed update.
  fixture.stdin.write('advance\n');
  expect(JSON.parse(await nextLine())).toEqual({ advanced: true });
  await pages.getByRole('button', { name: 'Plugin store', exact: true }).click();
  await section.getByRole('button', { name: 'Check for updates' }).click();
  await expect(section.getByRole('status')).toHaveText('Every catalog was fetched and checked.', { timeout: 30000 });
  await expect(basics).toContainText('Installed: 1.0.0 · newer version here');
  await expect(basics).toContainText('version 1.1.0');
  expect((await invoke('plugins_state')).plugins.find(p => p.id === PACK).version).toBe('1.0.0');
  await basics.getByRole('button', { name: 'Check update of Host basics' }).click();
  const update = section.getByRole('group', { name: 'Update of Host basics' });
  await expect(update).toContainText('version 1.0.0 → 1.1.0');
  await expect(update).toContainText('This update asks for nothing new.');
  await expect(update).toContainText(`Signed by the same key as before (${AUTHOR}).`);
  await page.screenshot({ path: path.join(directory, 'store-update.png') });
  await update.getByRole('button', { name: 'Apply update' }).click();
  await expect(section.getByRole('status')).toHaveText('Host basics updated to 1.1.0. It keeps working with the permissions you set.', { timeout: 30000 });
  await expect(basics).toContainText('Installed: 1.1.0');
  expect((await invoke('plugins_state')).plugins.find(p => p.id === PACK).install.signer_key_id).toBe(AUTHOR);
  results.push('Check for updates fetched every catalog and marked Host basics 1.1.0 as newer without changing anything; Check update showed 1.0.0 → 1.1.0, nothing new asked, the same key, and applying it updated the plugin');

  // 7. Everything is in Plugin activity.
  await pages.getByRole('button', { name: 'Plugin activity', exact: true }).click();
  const activity = page.getByRole('region', { name: 'Plugin activity', exact: true }).getByRole('table', { name: 'Plugin activity log' });
  for (const text of ['Fetched a catalog on schedule', 'Fetched a catalog for you', 'Catalog added by you', 'Catalog removed by you', 'Scheduled update checks set by you', 'every 6 hours', 'Refused: ']) await expect(activity).toContainText(text);
  await page.screenshot({ path: path.join(directory, 'store-activity.png') });
  results.push('Plugin activity names every fetch (scheduled or by the owner), each refusal, each catalog added or removed and each schedule change');

  expect(pageErrors).toEqual([]);
  await quit();
  fixture.stdin.end();
  await new Promise(resolve => fixture.once('exit', resolve));
  const seen = [...new Set(JSON.parse(await readFile(path.join(directory, 'store/requests.json'), 'utf8')))].sort();
  expect(seen).toEqual([
    '/a/host-basics-1.0.0.zip', '/a/host-basics-1.0.0.zip.minisig', '/a/host-basics-1.1.0.zip', '/a/host-basics-1.1.0.zip.minisig',
    '/b/homelab-map-1.0.0.zip', '/b/homelab-map-1.0.0.zip.minisig',
    '/bad-hash/index.json', '/bad-hash/index.json.minisig', '/bad-manifest/index.json', '/bad-manifest/index.json.minisig', '/bad-sig/index.json', '/bad-sig/index.json.minisig',
    '/first/index.json', '/first/index.json.minisig', '/third/index.json', '/third/index.json.minisig',
  ]);
  results.push('the store server received only catalogs the owner refreshed or checked and the archives the owner installed or updated, each with its .minisig; Host basics 1.2.0 from the other key was never downloaded');
  const proof = { result: 'pass', results, targets: 'loopback HTTPS store only', noRealHost: true, pageErrors, directory };
  await writeFile(path.join(directory, 'result.json'), JSON.stringify(proof, null, 2));
  console.log(JSON.stringify(proof, null, 2));
} catch (failure) {
  console.error(`Native plugin store proof failed in ${directory}.`);
  throw failure;
} finally {
  await browser?.close().catch(() => {});
  if (app && app.exitCode === null) { app.kill(); await new Promise(resolve => app.once('exit', resolve)); }
  if (fixture.exitCode === null) { fixture.stdin.end(); await Promise.race([new Promise(resolve => fixture.once('exit', resolve)), delay(5000)]); if (fixture.exitCode === null) fixture.kill(); }
  lines.close();
}
