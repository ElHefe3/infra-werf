// T084 acceptance in the real Windows app: the release binary with its
// built-in first-party catalog and key, and no test override, fetches the
// live catalog from GitHub and installs every plugin it lists through
// Settings -> Plugin store. Uses the network; not part of verify_native_suite.
//
//   $env:ATLAS_DESKTOP_BINARY = "target/release/atlas-native.exe"
//   mise run exec -- node scripts/verify_native_first_party_live.mjs
import { chromium, expect } from '@playwright/test';
import { spawn } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { mkdir, readdir, writeFile } from 'node:fs/promises';
import path from 'node:path';

const URL = 'https://raw.githubusercontent.com/ElHefe3/infrawerf-plugins/main/catalog/index.json';
const KEY_ID = '9D28377ACDE25041';
const CATALOG = 'InfraWerf first-party plugins';

const root = process.cwd();
const binary = process.env.ATLAS_DESKTOP_BINARY;
if (!binary) throw new Error('Set ATLAS_DESKTOP_BINARY to the release executable being verified.');
const directory = path.join(root, '.tools', `native-first-party-live-${randomUUID()}`);
await mkdir(directory, { recursive: false });
const plugins = path.join(directory, 'plugins');
await mkdir(plugins);
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
// No test certificate and no catalog override: exactly what a user runs.
const { ATLAS_LEGACY_DB, ATLAS_REPORTS_DIR, ATLAS_PLUGIN_TEST_CA, ATLAS_FIRST_PARTY_CATALOG, ...environment } = process.env;
let app, browser, page;
const pageErrors = [];
const results = [];
try {
  app = spawn(path.resolve(binary), [], {
    cwd: root, windowsHide: true, stdio: 'ignore',
    env: { ...environment, ATLAS_NATIVE_DB: path.join(directory, 'native.sqlite3'), ATLAS_PLUGINS_DIR: plugins, WEBVIEW2_USER_DATA_FOLDER: path.join(directory, 'webview'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=9241 --remote-debugging-address=127.0.0.1' },
  });
  for (let i = 0; i < 100; i++) {
    if (app.exitCode !== null) throw new Error('Native app exited during startup');
    try { if ((await fetch('http://127.0.0.1:9241/json/version')).ok) break; } catch {}
    await delay(200);
  }
  for (let attempt = 1; ; attempt++) {
    try { browser = await chromium.connectOverCDP('http://127.0.0.1:9241'); break; }
    catch (error) { if (attempt >= 30 || app.exitCode !== null) throw error; await delay(500); }
  }
  page = browser.contexts()[0].pages()[0];
  page.setDefaultTimeout(15000);
  page.on('pageerror', error => pageErrors.push(error.message));
  await expect(page.getByRole('button', { name: 'Quit InfraWerf' })).toBeVisible({ timeout: 30000 });
  await expect(page.locator('.loading-state')).toHaveCount(0, { timeout: 30000 });
  const invoke = (name, args) => page.evaluate(({ name, args }) => window.__TAURI_INTERNALS__.invoke(name, args), { name, args });

  await page.getByRole('navigation', { name: 'Main navigation' }).getByRole('button', { name: 'Settings', exact: true }).click();
  await page.getByRole('navigation', { name: 'Settings pages' }).getByRole('button', { name: 'Plugin store', exact: true }).click();
  const section = page.getByRole('region', { name: 'Plugin store', exact: true });

  const builtin = section.getByRole('region', { name: `Catalog ${URL}` });
  await expect(builtin).toContainText('Built in');
  await expect(builtin).toContainText(KEY_ID);
  results.push(`the release build lists the built-in catalog ${URL} with key ${KEY_ID}`);

  await builtin.getByRole('button', { name: /^Refresh/ }).click();
  await expect(section.getByRole('status')).toHaveText(`${CATALOG} fetched and checked.`, { timeout: 60000 });
  const catalog = section.getByRole('region', { name: `Catalog ${CATALOG}` });
  await expect(catalog).toContainText('Fetched and checked');
  const listed = (await invoke('store_state')).sources.find(s => s.builtin).plugins;
  expect(listed.length).toBeGreaterThan(0);
  results.push(`Refresh fetched the live catalog and verified its signature; it lists ${listed.map(p => `${p.entry.name} ${p.entry.version}`).join(', ')}`);
  await page.screenshot({ path: path.join(directory, 'store-live.png') });

  for (const { entry } of listed) {
    const item = catalog.getByRole('listitem', { name: `${entry.name} from ${CATALOG}` });
    await item.getByRole('button', { name: `Install ${entry.name}` }).click();
    await expect(section.getByRole('status')).toHaveText(`${entry.name} ${entry.version} installed. It is disabled: review and enable it under Plugins.`, { timeout: 60000 });
    await expect(item).toContainText(`Installed: ${entry.version}`);
  }
  const state = await invoke('plugins_state');
  for (const { entry } of listed) {
    const plugin = state.plugins.find(p => p.id === entry.id);
    expect(plugin?.version).toBe(entry.version);
    expect([plugin?.status, plugin?.trust, plugin?.install?.source_kind, plugin?.install?.source, plugin?.install?.signer_key_id, plugin?.read_only_first])
      .toEqual(['disabled', null, 'address', entry.archive, KEY_ID, false]);
  }
  expect((await readdir(plugins)).length).toBe(listed.length);
  const after = (await invoke('store_state')).sources.find(s => s.builtin).plugins;
  for (const p of after) { expect(p.same_signer).toBe(true); expect(p.newer).toBe(false); }
  results.push(`each plugin installed from its GitHub release address, checked against the catalog's SHA-256, key ${KEY_ID} and manifest, and arrived disabled`);
  await page.screenshot({ path: path.join(directory, 'store-installed.png') });

  const proof = { result: 'pass', results, pageErrors, directory };
  await writeFile(path.join(directory, 'result.json'), JSON.stringify(proof, null, 2));
  console.log(JSON.stringify(proof, null, 2));
} catch (failure) {
  console.error(`Live first-party proof failed in ${directory}.`);
  throw failure;
} finally {
  if (page && app?.exitCode === null) await page.getByRole('button', { name: 'Quit InfraWerf' }).click().catch(() => {});
  await delay(2000);
  await browser?.close().catch(() => {});
  if (app && app.exitCode === null) { app.kill(); await new Promise(resolve => app.once('exit', resolve)); }
}
