// Actual Windows Tauri/WebView2 proof for the Safety settings page (F31/T072):
// a fresh install is strict; changes are refused with no PIN and while locked;
// a profile and a single value change only what they list and are logged; a
// plugin's safety level is changed from the page and logged; the loosened
// count shows on the plugin's page; strict again restores everything; Lock now
// can be pressed while a server workspace dialog is open.
import { chromium, expect } from '@playwright/test';
import { spawn } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';

const root = process.cwd();
const directory = path.join(root, '.tools', `native-safety-proof-${randomUUID()}`);
await mkdir(directory, { recursive: false });
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
const plugins = path.join(directory, 'plugins');
await mkdir(plugins);
const MAP = 'org.example.homelab-map';
const PIN = '4821';
const database = path.join(directory, 'native.sqlite3');
const { ATLAS_LEGACY_DB, ATLAS_REPORTS_DIR, ...environment } = process.env;
let app, browser, page;
const pageErrors = [];
const results = [];
try {
  app = spawn(process.env.ATLAS_DESKTOP_BINARY ? path.resolve(process.env.ATLAS_DESKTOP_BINARY) : path.join(root, 'target/debug/atlas-native.exe'), [], {
    cwd: root, windowsHide: true,
    env: { ...environment, ATLAS_NATIVE_DB: database, ATLAS_PLUGINS_DIR: plugins, WEBVIEW2_USER_DATA_FOLDER: path.join(directory, 'webview'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=9261 --remote-debugging-address=127.0.0.1' },
    stdio: 'ignore',
  });
  for (let i = 0; i < 100; i++) {
    if (app.exitCode !== null) throw new Error('Native app exited during startup');
    try { if ((await fetch('http://127.0.0.1:9261/json/version')).ok) break; } catch {}
    await delay(200);
  }
  browser = await chromium.connectOverCDP('http://127.0.0.1:9261');
  page = browser.contexts()[0].pages()[0];
  page.setDefaultTimeout(15000);
  await page.waitForLoadState('domcontentloaded');
  page.on('pageerror', error => pageErrors.push(error.message));
  await expect(page.getByRole('button', { name: 'Quit InfraWerf' })).toBeVisible({ timeout: 30000 });
  await expect(page.locator('.loading-state')).toHaveCount(0, { timeout: 30000 });
  const invoke = (name, args) => page.evaluate(({ name, args }) => window.__TAURI_INTERNALS__.invoke(name, args), { name, args });
  const code = (name, args) => page.evaluate(async ({ name, args }) => { try { await window.__TAURI_INTERNALS__.invoke(name, args); return 'ok'; } catch (error) { return error?.code ?? String(error); } }, { name, args });
  const log = async () => (await invoke('plugin_activity', { limit: 200 })).entries.filter(e => ['set_policy_profile', 'set_policy_value', 'set_safety_level'].includes(e.action)).map(e => [e.action, e.detail]).reverse();

  // 1. A fresh install is strict and loosens nothing.
  const start = await invoke('policy_state');
  expect([start.profile, start.matches_profile, start.loosened_count]).toEqual(['strict', 'strict', 0]);
  await page.getByRole('navigation', { name: 'Main navigation' }).getByRole('button', { name: 'Settings', exact: true }).click();
  const pages = page.getByRole('navigation', { name: 'Settings pages' });
  await pages.getByRole('button', { name: 'Safety', exact: true }).click();
  const safety = page.getByRole('region', { name: 'Safety', exact: true });
  await expect(safety.getByRole('radio', { name: /^Strict/ })).toBeChecked();
  await expect(safety.getByLabel('Profile status')).toContainText('Matches the Strict profile exactly.');
  await page.screenshot({ path: path.join(directory, 'safety-strict.png'), fullPage: true });
  results.push('a fresh install is on strict, matches it exactly and shows nothing loosened');

  // 2. With no PIN set, every change is refused and the page says to set one.
  await expect(safety.locator('[data-blocked]')).toContainText('Set a PIN first');
  await expect(safety.getByRole('radio', { name: /^Balanced/ })).toBeDisabled();
  expect(await code('policy_set_profile', { profile: 'open' })).toBe('denied');
  expect(await code('policy_set_value', { setting: 'schedule.min_minutes', value: '1' })).toBe('denied');
  expect((await invoke('policy_state')).loosened_count).toBe(0);
  results.push('with no PIN set the profile and value commands were refused with "denied", nothing changed, and the page told the owner to set a PIN first');

  // 3. With a PIN set and the app locked, the core asks for the PIN.
  await invoke('pin_set', { current: null, pin: PIN });
  await invoke('pin_lock');
  expect(await code('policy_set_profile', { profile: 'open' })).toBe('pin_required');
  expect((await invoke('policy_state')).loosened_count).toBe(0);
  await page.reload();
  await expect(page.getByRole('button', { name: 'Quit InfraWerf' })).toBeVisible({ timeout: 30000 });
  await page.getByRole('navigation', { name: 'Main navigation' }).getByRole('button', { name: 'Settings', exact: true }).click();
  await pages.getByRole('button', { name: 'Safety', exact: true }).click();
  await safety.getByRole('radio', { name: /^Balanced/ }).click();
  const dialog = page.getByRole('dialog');
  await dialog.getByLabel('PIN', { exact: true }).fill(PIN);
  await dialog.getByRole('button', { name: 'Unlock', exact: true }).click();
  await expect(safety.locator('[data-safety-message]')).toHaveText('Balanced profile in force.');
  results.push('locked, the core refused with pin_required; choosing Balanced on the page asked for the PIN, then applied it');

  // 4. Balanced changes exactly the values it lists, and the change is logged.
  const balanced = await invoke('policy_state');
  expect([balanced.profile, balanced.matches_profile]).toEqual(['balanced', 'balanced']);
  const loosened = balanced.entries.filter(e => e.loosened).map(e => e.setting).sort();
  expect(loosened).toEqual(['commands.max_duration_secs', 'commands.max_output_bytes', 'install.max_archive_bytes', 'manifest.max_contributions', 'manifest.max_manifest_bytes', 'packs.max_argument_chars', 'packs.max_arguments', 'sandbox.fuel', 'sandbox.host_calls', 'sandbox.memory_bytes', 'schedule.failure_limit', 'schedule.min_minutes']);
  expect(balanced.entries.filter(e => !e.loosened).every(e => e.current === e.default)).toBe(true);
  expect((await log())[0][0]).toBe('set_policy_profile');
  await page.screenshot({ path: path.join(directory, 'safety-balanced.png'), fullPage: true });
  results.push(`Balanced loosened exactly ${loosened.length} settings, all in its list; nothing else moved, and the profile change is in the activity log`);

  // 5. One value changed by hand is marked "Changed from profile".
  await safety.getByLabel('schedule.min_minutes value').fill('3');
  await safety.getByRole('button', { name: 'Save schedule.min_minutes' }).click();
  await expect(safety.locator('[data-safety-message]')).toHaveText('schedule.min_minutes saved.');
  await expect(safety.getByLabel('Profile status')).toContainText('some values were changed by hand');
  await expect(safety.locator('tr', { hasText: 'schedule.min_minutes' }).locator('.safety-mark')).toHaveText('Changed from profile');
  expect((await log()).at(-1)).toEqual(['set_policy_value', 'schedule.min_minutes: 2 -> 3']);
  await safety.getByLabel('schedule.min_minutes value').fill('0');
  await safety.getByRole('button', { name: 'Save schedule.min_minutes' }).click();
  await expect(safety.getByRole('alert')).toBeVisible();
  expect((await invoke('policy_state')).entries.find(e => e.setting === 'schedule.min_minutes').current).toBe('3');
  results.push('editing schedule.min_minutes to 3 was logged as "2 -> 3" and marked "Changed from profile"; 0 was refused and the value stayed 3');

  // 6. A plugin's safety level is changed from the page, and logged.
  const report = await invoke('plugin_install', { request: { source: { kind: 'folder', path: path.join(root, 'examples/homelab-map') } } });
  expect(report.problem).toBe(null);
  await page.reload();
  await expect(page.getByRole('button', { name: 'Quit InfraWerf' })).toBeVisible({ timeout: 30000 });
  await page.getByRole('navigation', { name: 'Main navigation' }).getByRole('button', { name: 'Settings', exact: true }).click();
  await pages.getByRole('button', { name: 'Safety', exact: true }).click();
  const select = safety.getByLabel('Safety level for Homelab map');
  await expect(select).toHaveValue('sandboxed');
  await select.selectOption('trusted');
  await expect(safety.locator('[data-safety-message]')).toHaveText('Homelab map is now trusted.');
  expect((await log()).at(-1)).toEqual(['set_safety_level', 'sandboxed -> trusted']);
  expect((await invoke('plugins_state')).plugins.find(p => p.id === MAP).safety_effects.length).toBe(3);
  await select.selectOption('sandboxed');
  await expect(select).toHaveValue('sandboxed');
  expect((await log()).at(-1)).toEqual(['set_safety_level', 'trusted -> sandboxed']);
  expect(await code('plugin_set_level', { pluginId: MAP, level: 'root' })).toBe('invalid_input');
  results.push('Homelab map was raised to trusted and lowered again from the Safety page; each change is logged with the previous level, and an unknown level is refused');

  // 7. The plugin's page shows how many safety settings are loosened.
  await pages.getByRole('button', { name: 'Plugins', exact: true }).click();
  await page.getByRole('region', { name: 'Plugins', exact: true }).getByRole('button', { name: 'Configure Homelab map', exact: true }).click();
  const pluginPage = page.getByRole('region', { name: 'Homelab map plugin', exact: true });
  await expect(pluginPage.locator('.loosened-note')).toContainText('safety settings are loosened');
  results.push('the plugin page says how many safety settings are loosened');

  // The activity page names each change in words, not by its internal action.
  await pages.getByRole('button', { name: 'Plugin activity', exact: true }).click();
  const activity = page.getByRole('region', { name: 'Plugin activity', exact: true }).getByRole('table', { name: 'Plugin activity log' });
  for (const text of ['Safety profile changed by you', 'strict -> balanced', 'Safety setting changed by you', 'schedule.min_minutes: 2 -> 3', 'Safety level changed by you', 'sandboxed -> trusted']) await expect(activity).toContainText(text);
  await expect(activity).not.toContainText('Asked to use set_');
  results.push('the Plugin activity page shows each profile, setting and level change in words with what changed');

  // 8. Back to strict restores today's values, and a locked app refuses again.
  await pages.getByRole('button', { name: 'Safety', exact: true }).click();
  await safety.getByRole('radio', { name: /^Strict/ }).click();
  await expect(safety.locator('[data-safety-message]')).toHaveText('Strict profile in force.');
  const strict = await invoke('policy_state');
  expect([strict.profile, strict.matches_profile, strict.loosened_count]).toEqual(['strict', 'strict', 0]);
  await invoke('pin_lock');
  expect(await code('plugin_set_level', { pluginId: MAP, level: 'trusted' })).toBe('pin_required');
  results.push('switching to Strict restored every value; while locked, even a level change is refused');

  // 9. Lock now is reachable while a server workspace (a modal) is open.
  await invoke('add_server', { input: { name: 'Lock target', host: 'lock-target.invalid' } });
  await invoke('pin_unlock', { pin: PIN });
  await page.reload();
  await expect(page.getByRole('button', { name: 'Quit InfraWerf' })).toBeVisible({ timeout: 30000 });
  await page.getByRole('button', { name: 'Open Lock target workspace', exact: true }).click();
  const workspace = page.getByRole('dialog', { name: 'Lock target', exact: true });
  await expect(workspace).toBeVisible();
  await expect(workspace.getByRole('button', { name: /Lock now/ })).toBeVisible();
  await page.screenshot({ path: path.join(directory, 'workspace-unlocked.png'), fullPage: true });
  await workspace.getByRole('button', { name: /Lock now/ }).click();
  await expect.poll(async () => (await invoke('pin_status')).unlocked).toBe(false);
  await expect(workspace.getByRole('button', { name: /Lock now/ })).toHaveCount(0);
  await expect(workspace).toBeVisible();
  await page.screenshot({ path: path.join(directory, 'workspace-locked.png'), fullPage: true });
  await workspace.getByRole('button', { name: 'Close dialog' }).click();
  await expect(workspace).toHaveCount(0);
  results.push('with a server workspace open, its own Lock now button locked InfraWerf and then hid itself');

  expect(pageErrors).toEqual([]);
  const proof = { result: 'pass', results, targets: 'local files only', noRealHost: true, pageErrors, directory };
  await writeFile(path.join(directory, 'result.json'), JSON.stringify(proof, null, 2));
  console.log(JSON.stringify(proof, null, 2));
  await page.getByRole('button', { name: 'Quit InfraWerf' }).click().catch(() => {});
  await expect.poll(() => app.exitCode, { timeout: 15000 }).not.toBe(null);
} catch (failure) {
  console.error(`Native safety proof failed in ${directory}.`);
  await page?.screenshot({ path: path.join(directory, 'failure.png') }).catch(() => {});
  throw failure;
} finally {
  await browser?.close().catch(() => {});
  if (app && app.exitCode === null) { app.kill(); await new Promise(resolve => app.once('exit', resolve)); }
}
