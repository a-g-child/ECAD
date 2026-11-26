/** Live chrome previews remain outside document state and preserve native radio/input ownership. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { menuCommand, clickCommand } from './command-surface.mjs';
export function registerAppearancePreferences({ page, until, root }) {
  const dialog = (p) => p.getByRole('dialog', { name: 'Preferences', exact: true });
  const button = (p, name) => dialog(p).getByRole('button', { name, exact: true });
  const radio = (p, name) => dialog(p).getByRole('radio', { name, exact: true });
  const open = async (p) => {
    await menuCommand(p, 'View', 'workspace.appearance');
    await dialog(p).waitFor();
  };
  const observed = (p) =>
    p.evaluate(
      async () =>
        (
          await (
            await fetch('/bridge', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: '{"type":"snapshot"}',
            })
          ).json()
        ).ok.snapshot,
    );
  const theme = (p) => p.locator('html').getAttribute('data-theme');
  const stored = (p) => p.evaluate(() => localStorage.getItem('ecad.appearance.v1'));
  test('appearance storage updates other windows without replacing an open local preview', async () => {
    const seed = await page();
    const browser = seed.context().browser();
    await seed.close();
    const shared = await browser.newContext({ viewport: { width: 1360, height: 880 } });
    const p = await shared.newPage();
    const errors = [];
    p.on('pageerror', (error) => errors.push(error.message));
    await p.goto('http://127.0.0.1:1421');
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
    await open(p);
    await radio(p, 'Light').check();
    const before = await observed(p);
    const peer = await shared.newPage();
    peer.on('pageerror', (error) => errors.push(error.message));
    await peer.goto('http://127.0.0.1:1421');
    await peer.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
    await peer.evaluate(() =>
      localStorage.setItem(
        'ecad.appearance.v1',
        JSON.stringify({ version: 2, theme: 'dark', density: 'comfortable', palette: 'kiln' }),
      ),
    );
    assert.equal(await theme(p), 'light');
    await button(p, 'Cancel').click();
    await until(async () => (await theme(p)) === 'dark');
    assert.equal(await p.locator('html').getAttribute('data-density'), 'comfortable');
    assert.equal(await p.locator('html').getAttribute('data-palette'), 'kiln');
    assert.deepEqual((await observed(p)).revision, before.revision);
    assert.deepEqual(errors, []);
    await peer.close();
    await p.close();
    await shared.close();
  });
  test('appearance previews cancel and apply coherently, persist and preserve sheet drafts and drawing colours', async () => {
    const p = await page();
    await p.emulateMedia({ colorScheme: 'light' });
    await p.locator('.tree-item[data-object="label:00000000000000000000000000000001"]').click();
    const font = p.getByRole('textbox', { name: 'Font family', exact: true }),
      original = await font.inputValue();
    await font.fill('Appearance keeps this draft');
    await until(async () => !!(await observed(p)).inspector_pending);
    const before = await observed(p),
      bounds = await p.locator('.editor-center').boundingBox();
    const ink = await p.locator('svg.drawing text.ink').first().getAttribute('fill');
    await open(p);
    await radio(p, 'Dark').focus();
    await p.keyboard.press('Space');
    await radio(p, 'Comfortable').check();
    assert.equal(await theme(p), 'dark');
    assert.equal(await stored(p), null);
    assert.equal(await p.locator('html').getAttribute('data-density'), 'comfortable');
    assert.deepEqual(await p.locator('.editor-center').boundingBox(), bounds);
    assert.equal(await p.locator('svg.drawing text.ink').first().getAttribute('fill'), ink);
    await p.screenshot({ path: resolve(root, 'target/ui/appearance-dark.png') });
    await p.keyboard.press('Escape');
    assert.equal(await theme(p), 'light');
    assert.equal(await stored(p), null);
    await open(p);
    await radio(p, 'Dark').check();
    await button(p, 'Apply').click();
    assert.equal(await dialog(p).isVisible(), true);
    assert.match(await stored(p), /dark/);
    await radio(p, 'Light').check();
    await button(p, 'Cancel').click();
    assert.equal(await theme(p), 'dark');
    assert.equal(await font.inputValue(), 'Appearance keeps this draft');
    const after = await observed(p);
    for (const f of ['revision', 'scene', 'inspector_pending', 'dirty'])
      assert.deepEqual(after[f], before[f]);
    await font.press('Escape');
    await until(async () => !(await observed(p)).inspector_pending);
    assert.equal(await font.inputValue(), original);
    await p.reload();
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
    assert.equal(await theme(p), 'dark');
    await open(p);
    await radio(p, 'System').check();
    await button(p, 'OK').click();
    await p.emulateMedia({ colorScheme: 'light' });
    await until(async () => (await theme(p)) === 'light');
    await p.emulateMedia({ colorScheme: 'dark' });
    await until(async () => (await theme(p)) === 'dark');
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('appearance preference recovery retains unsupported data until explicit reset and reports failed writes', async () => {
    const p = await page();
    for (const raw of [
      '{bad',
      '{"version":2,"theme":"dark","density":"compact"}',
      '{"version":1,"theme":"other","density":"compact"}',
      '{"version":2,"theme":"dark","density":"compact","palette":"unknown"}',
    ]) {
      await p.evaluate((raw) => localStorage.setItem('ecad.appearance.v1', raw), raw);
      await p.reload();
      await p.waitForFunction(() =>
        document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
      );
      await open(p);
      assert.match(await dialog(p).innerText(), /retained/);
      await radio(p, 'Dark').check();
      await button(p, 'Apply').click();
      assert.equal(await stored(p), raw);
      await button(p, 'Reset appearance').click();
      await button(p, 'Cancel').click();
      assert.equal(await stored(p), raw);
      assert.equal(await theme(p), 'dark');
      await open(p);
      await button(p, 'Reset appearance').click();
      await button(p, 'OK').click();
      assert.deepEqual(JSON.parse(await stored(p)), {
        version: 2,
        palette: 'charcoal',
        theme: 'system',
        density: 'compact',
      });
    }
    await p.evaluate(() => {
      const original = Storage.prototype.setItem;
      Storage.prototype.setItem = function (k, v) {
        if (k === 'ecad.appearance.v1') throw new DOMException('Full', 'QuotaExceededError');
        return original.call(this, k, v);
      };
    });
    await open(p);
    await radio(p, 'Dark').check();
    await button(p, 'Apply').click();
    assert.match(await dialog(p).innerText(), /session only/);
    await button(p, 'Cancel').click();
    assert.equal(await theme(p), 'dark');
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('compact grid uses native segmented choices, validates drafts and shares appearance with definition editors', async () => {
    const p = await page();
    const before = await observed(p);
    await open(p);
    await radio(p, 'Dark').check();
    await button(p, 'OK').click();
    await p.setViewportSize({ width: 960, height: 640 });
    const toggle = p.locator('.statusbar [data-action="drawing.grid.toggle"]');
    await toggle.click({ button: 'right' });
    const grid = p.getByRole('dialog', { name: 'Drawing grid settings', exact: true });
    await grid.waitFor();
    assert.ok((await grid.boundingBox()).width <= 380);
    assert.equal(
      await grid.getByRole('combobox', { name: 'Grid appearance', exact: true }).count(),
      0,
    );
    const dots = grid.getByRole('radio', { name: 'Dots', exact: true }),
      lines = grid.getByRole('radio', { name: 'Lines', exact: true });
    await dots.check();
    await dots.focus();
    await p.keyboard.press('ArrowRight');
    assert.equal(await lines.isChecked(), true);
    const spacing = grid.getByRole('textbox', { name: /Grid spacing/ });
    await spacing.fill('0');
    await grid.getByRole('button', { name: 'Apply grid settings', exact: true }).click();
    assert.equal(await grid.isVisible(), true);
    assert.match(await grid.getByRole('alert').innerText(), /Enter spacing/);
    await spacing.fill('2 mm');
    await p.screenshot({ path: resolve(root, 'target/ui/grid-compact-dark.png') });
    await grid.getByRole('button', { name: 'Apply grid settings', exact: true }).click();
    await grid.waitFor({ state: 'hidden' });
    assert.deepEqual((await observed(p)).revision, before.revision);
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await clickCommand(p, 'Drawing templates');
    const template = p.getByRole('tabpanel', { name: 'Template', exact: true });
    await template.waitFor();
    await open(p);
    await radio(p, 'Light').check();
    await button(p, 'Cancel').click();
    assert.equal(await theme(p), 'dark');
    await clickCommand(p, 'Close template editor', template);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
