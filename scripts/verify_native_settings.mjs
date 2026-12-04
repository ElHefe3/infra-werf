// Actual Windows Tauri/WebView2 proof for the layered settings (F30/T073) and
// shared-setting sync (T074): a value's source layer is shown; the owner's own
// value and the workspace value resolve in order and a lock is respected;
// workspace values need the PIN; a workspace change is "not yet shared", also
// after a restart; against the stand-in server it goes offline, shared,
// refused and replaced, each visible on the map and in Preferences.
//
// Needs a build with the `standin-sync` feature (ATLAS_DESKTOP_BINARY). If
// ATLAS_RELEASE_BINARY is set, it also checks that build has no stand-in.
import { chromium, expect } from '@playwright/test';
import { spawn } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';

const root = process.cwd();
const directory = path.join(root, '.tools', `native-settings-proof-${randomUUID()}`);
await mkdir(directory, { recursive: false });
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
const PIN = '4821';
const PAGE = 'activity.page_size';
const database = path.join(directory, 'native.sqlite3');
const { ATLAS_LEGACY_DB, ATLAS_REPORTS_DIR, ...environment } = process.env;
let app, browser, page;
const pageErrors = [];
const results = [];

async function launch(binary, port, profile) {
  const child = spawn(path.resolve(binary), [], {
    cwd: root, windowsHide: true,
    env: { ...environment, ATLAS_NATIVE_DB: database, ATLAS_PLUGINS_DIR: path.join(directory, 'plugins'), WEBVIEW2_USER_DATA_FOLDER: path.join(directory, profile), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} --remote-debugging-address=127.0.0.1` },
    stdio: 'ignore',
  });
  for (let i = 0; i < 100; i++) {
    if (child.exitCode !== null) throw new Error('Native app exited during startup');
    try { if ((await fetch(`http://127.0.0.1:${port}/json/version`)).ok) break; } catch {}
    await delay(200);
  }
  const cdp = await chromium.connectOverCDP(`http://127.0.0.1:${port}`);
  const tab = cdp.contexts()[0].pages()[0];
  tab.setDefaultTimeout(15000);
  await tab.waitForLoadState('domcontentloaded');
  tab.on('pageerror', error => pageErrors.push(error.message));
  await expect(tab.getByRole('button', { name: 'Quit InfraWerf' })).toBeVisible({ timeout: 30000 });
  await expect(tab.locator('.loading-state')).toHaveCount(0, { timeout: 30000 });
  return { child, cdp, tab };
}

async function quit() {
  await page.getByRole('button', { name: 'Quit InfraWerf' }).click().catch(() => {});
  await expect.poll(() => app.exitCode, { timeout: 15000 }).not.toBe(null);
  await browser.close().catch(() => {});
}

const invoke = (name, args) => page.evaluate(({ name, args }) => window.__TAURI_INTERNALS__.invoke(name, args), { name, args });
const code = (name, args) => page.evaluate(async ({ name, args }) => { try { await window.__TAURI_INTERNALS__.invoke(name, args); return 'ok'; } catch (error) { return error?.code ?? String(error); } }, { name, args });

try {
  await mkdir(path.join(directory, 'plugins'));
  if (process.env.ATLAS_RELEASE_BINARY) {
    ({ child: app, cdp: browser, tab: page } = await launch(process.env.ATLAS_RELEASE_BINARY, 9264, 'webview-release'));
    expect(await code('standin_sync', { online: true, refuse: [], hold: null })).toBe('not_found');
    expect(await code('standin_sync_pass')).toBe('not_found');
    expect((await invoke('sync_status')).state).toBe('local_only');
    await quit();
    results.push('the release build has no stand-in server: both stand-in commands answer not_found and the workspace stays local only');
  }

  const binary = process.env.ATLAS_DESKTOP_BINARY ?? 'target/debug/atlas-native.exe';
  ({ child: app, cdp: browser, tab: page } = await launch(binary, 9263, 'webview'));
  const openPreferences = async () => {
    await page.getByRole('navigation', { name: 'Main navigation' }).getByRole('button', { name: 'Settings', exact: true }).click();
    const pages = page.getByRole('navigation', { name: 'Settings pages' });
    await pages.getByRole('button', { name: 'PIN', exact: true }).click();
    await pages.getByRole('button', { name: 'General', exact: true }).click();
    return page.getByRole('region', { name: 'Preferences', exact: true });
  };
  const announce = () => page.evaluate(() => window.dispatchEvent(new Event('infrawerf:sync-changed')));
  const badge = () => page.locator('.sync-badge');
  let prefs = await openPreferences();
  const row = () => prefs.getByRole('listitem').filter({ has: page.getByRole('spinbutton', { name: 'Activity entries per page' }) });
  const number = () => prefs.getByRole('spinbutton', { name: 'Activity entries per page' });
  const workspaceGroup = () => prefs.getByRole('group', { name: 'Workspace value for Activity entries per page' });

  // 1. A fresh workspace: defaults, local only, no mark on the map.
  await expect(prefs.locator('[data-sync]')).toHaveText('Local only: no server is set up.');
  await expect(row().locator('[data-layer]')).toHaveText('Built-in default');
  await expect(workspaceGroup().locator('[data-workspace-value]')).toHaveText('No workspace value.');
  await expect(badge()).toHaveCount(0);
  results.push('a fresh workspace shows each setting from its built-in default, "Local only" in Preferences and no sharing mark on the map');

  // 2. The owner's own value answers first, and can be removed again.
  await number().fill('50');
  await number().press('Tab');
  await expect(row().locator('[data-layer]')).toHaveText('Your own choice');
  expect((await invoke('settings_state')).find(r => r.key === PAGE)).toMatchObject({ value: 50, layer: 'person' });
  await row().getByRole('button', { name: 'Use the default' }).click();
  await expect(row().locator('[data-layer]')).toHaveText('Built-in default');
  expect((await invoke('sync_status')).queued).toBe(0);
  results.push('an own value of 50 showed as "Your own choice" and "Use the default" returned to the built-in 100; own values are never queued for sharing');

  // 3. With no PIN, workspace values cannot change and the page says why.
  await expect(prefs.locator('[data-workspace-blocked]')).toContainText('Set a PIN first');
  await expect(workspaceGroup().getByRole('button', { name: /for the workspace$/ })).toBeDisabled();
  expect(await code('workspace_setting_set', { key: PAGE, value: 100, locked: true })).toBe('denied');
  expect((await invoke('sync_status')).queued).toBe(0);
  results.push('with no PIN set, the workspace controls are disabled with "Set a PIN first" and the command is refused with "denied"');

  // 4. With a PIN, setting the workspace value asks for it, locks the setting and queues the change.
  await invoke('pin_set', { current: null, pin: PIN });
  await invoke('pin_lock');
  expect(await code('workspace_setting_set', { key: PAGE, value: 100, locked: true })).toBe('pin_required');
  await page.reload();
  await expect(page.getByRole('button', { name: 'Quit InfraWerf' })).toBeVisible({ timeout: 30000 });
  prefs = await openPreferences();
  await number().fill('75');
  await number().press('Tab');
  await expect(row().locator('[data-layer]')).toHaveText('Your own choice');
  await workspaceGroup().getByRole('checkbox', { name: 'Lock it' }).click();
  await expect(workspaceGroup().getByRole('checkbox', { name: 'Lock it' })).toBeChecked();
  await workspaceGroup().getByRole('button', { name: 'Set 75 for the workspace' }).click();
  const pinDialog = page.getByRole('dialog', { name: 'Enter your PIN' });
  await pinDialog.getByLabel('PIN', { exact: true }).fill(PIN);
  await pinDialog.getByRole('button', { name: 'Unlock', exact: true }).click();
  await expect(workspaceGroup().locator('[data-workspace-value]')).toHaveText('Workspace value: 75, locked.');
  await expect(row().locator('[data-layer]')).toHaveText('Set by the workspace (locked)');
  await expect(number()).toBeDisabled();
  expect(await code('setting_set', { key: PAGE, value: 20 })).toBe('denied');
  await expect(prefs.locator('[data-sync]')).toHaveText('Not yet shared: 1 change waiting for a server.');
  await expect(badge()).toHaveText('Not yet shared (1)');
  await page.screenshot({ path: path.join(directory, 'not-yet-shared.png') });
  results.push('locked, setting the workspace value asked for the PIN; afterwards it read "Workspace value: 75, locked", the own value was overridden and could not be changed, and the map and Preferences both said "Not yet shared (1)"');

  // 5. The queue and the values survive a restart.
  await quit();
  ({ child: app, cdp: browser, tab: page } = await launch(binary, 9263, 'webview'));
  prefs = await openPreferences();
  await expect(badge()).toHaveText('Not yet shared (1)');
  await expect(row().locator('[data-layer]')).toHaveText('Set by the workspace (locked)');
  results.push('after quitting and starting again the change was still queued and the locked workspace value still answered');
  // A restart locks InfraWerf again; unlock for the workspace changes below.
  await invoke('pin_unlock', { pin: PIN });

  // 6. A server that cannot be reached: offline, nothing lost.
  await invoke('standin_sync', { online: false, refuse: [], hold: null });
  let status = await invoke('standin_sync_pass');
  expect([status.state, status.queued]).toEqual(['offline', 1]);
  await announce();
  await expect(badge()).toHaveText('Server offline (1)');
  prefs = await openPreferences();
  await expect(prefs.locator('[data-sync]')).toHaveText('Offline: stand-in server cannot be reached; 1 change waiting.');
  results.push('with the stand-in server switched off, a sync pass left the change queued and both the map and Preferences said the server is offline');

  // 7. The server back on: shared, with the owner named on the change.
  await invoke('standin_sync', { online: true, refuse: [], hold: null });
  status = await invoke('standin_sync_pass');
  expect([status.state, status.queued]).toEqual(['shared', 0]);
  expect(status.changes.map(c => [c.state, c.actor])).toEqual([['accepted', 'owner']]);
  await announce();
  await expect(badge()).toHaveText('Shared');
  prefs = await openPreferences();
  await expect(prefs.locator('[data-sync]')).toHaveText('Shared with stand-in server.');
  results.push('switched back on, the queued change was accepted, named "owner" as its actor, and the workspace showed "Shared"');

  // 8. A refused change keeps the local value and shows out of sync until dismissed.
  await invoke('standin_sync', { online: true, refuse: [PAGE], hold: null });
  await workspaceGroup().getByRole('button', { name: 'Remove workspace value' }).click();
  await expect(workspaceGroup().locator('[data-workspace-value]')).toHaveText('No workspace value.');
  await expect(badge()).toHaveText('Not yet shared (1)');
  status = await invoke('standin_sync_pass');
  expect(status.state).toBe('out_of_sync');
  await announce();
  await expect(badge()).toHaveText('Out of sync');
  prefs = await openPreferences();
  const unresolvedList = prefs.getByRole('list', { name: 'Changes the server refused or replaced' });
  await expect(unresolvedList).toContainText('Activity entries per page: the server refused it (your role may not change this).');
  await expect(workspaceGroup().locator('[data-workspace-value]')).toHaveText('No workspace value.');
  await unresolvedList.getByRole('button', { name: 'Dismiss' }).click();
  await expect(unresolvedList).toHaveCount(0);
  await expect(badge()).toHaveText('Shared');
  results.push('a refused removal kept the local result, showed "Out of sync" with the reason until dismissed, then the workspace read "Shared" again');

  // 9. Someone else's newer value wins over a change made on an older one.
  await invoke('standin_sync', { online: true, refuse: [], hold: { key: PAGE, value: 25, locked: false } });
  const lockBox = workspaceGroup().getByRole('checkbox', { name: 'Lock it' });
  if (await lockBox.isChecked()) await lockBox.click();
  await expect(lockBox).not.toBeChecked();
  await workspaceGroup().getByRole('button', { name: /^Set \d+ for the workspace$/ }).click();
  status = await invoke('standin_sync_pass');
  expect(status.state).toBe('out_of_sync');
  expect(status.changes.find(c => c.state === 'replaced')?.detail).toMatch(/the server's value won \(revision \d+\)/);
  await announce();
  prefs = await openPreferences();
  await expect(workspaceGroup().locator('[data-workspace-value]')).toHaveText('Workspace value: 25.');
  await expect(prefs.getByRole('list', { name: 'Changes the server refused or replaced' })).toContainText('your value was replaced');
  await page.screenshot({ path: path.join(directory, 'replaced.png') });
  await prefs.getByRole('list', { name: 'Changes the server refused or replaced' }).getByRole('button', { name: 'Dismiss' }).click();
  await expect(badge()).toHaveText('Shared');
  results.push('another person\'s newer value (25) on the server replaced a change made on an older revision; Preferences showed the server\'s value and "your value was replaced" until dismissed');

  expect(pageErrors).toEqual([]);
  const proof = { result: 'pass', results, targets: 'local files and an in-memory stand-in server only', noRealHost: true, pageErrors, directory };
  await writeFile(path.join(directory, 'result.json'), JSON.stringify(proof, null, 2));
  console.log(JSON.stringify(proof, null, 2));
  await quit();
} catch (failure) {
  console.error(`Native settings proof failed in ${directory}.`);
  await page?.screenshot({ path: path.join(directory, 'failure.png') }).catch(() => {});
  throw failure;
} finally {
  await browser?.close().catch(() => {});
  if (app && app.exitCode === null) { app.kill(); await new Promise(resolve => app.once('exit', resolve)); }
}
