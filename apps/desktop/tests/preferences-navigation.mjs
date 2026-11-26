/** Preferences compose real workspace owners while keeping document and draft authority separate. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { menuCommand } from './command-surface.mjs';

export function registerPreferencesNavigation({ page, until, root }) {
  const dialog = (p) => p.getByRole('dialog', { name: 'Preferences', exact: true });
  const category = (p, name) => dialog(p).getByRole('tab', { name, exact: true });
  const radio = (p, name) => dialog(p).getByRole('radio', { name, exact: true });
  const button = (p, name) => dialog(p).getByRole('button', { name, exact: true });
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
  const saved = (p) =>
    p.evaluate(() =>
      ['ecad.appearance.v1', 'ecad.workspace-layout.v1', 'ecad.length-unit'].map((k) =>
        localStorage.getItem(k),
      ),
    );
  const open = async (p) => {
    await menuCommand(p, 'View', 'workspace.appearance');
    await dialog(p).waitFor();
  };
  const reload = async (p) => {
    await p.reload();
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
  };

  test('preference categories and search reveal real fields with native keyboard and composition ownership', async () => {
    const p = await page({ units: null });
    try {
      const before = await observed(p);
      await p.setViewportSize({ width: 960, height: 640 });
      await open(p);
      assert.deepEqual(await dialog(p).getByRole('tab').allTextContents(), [
        'Appearance',
        'Layout',
        'Measurement units',
      ]);
      const search = dialog(p).getByRole('searchbox', { name: 'Search preferences', exact: true });
      await category(p, 'Appearance').focus();
      await p.keyboard.press('ArrowDown');
      assert.equal(await category(p, 'Layout').getAttribute('aria-selected'), 'true');
      await p.keyboard.press('End');
      assert.equal(await category(p, 'Measurement units').getAttribute('aria-selected'), 'true');
      await p.keyboard.press(`${process.platform === 'darwin' ? 'Meta' : 'Control'}+f`);
      assert.equal(await search.evaluate((n) => n === document.activeElement), true);
      await search.fill('length inches');
      assert.equal(await dialog(p).getByRole('tab').count(), 1);
      await p.keyboard.press('Enter');
      assert.equal(await radio(p, 'mm').evaluate((n) => n === document.activeElement), true);
      await search.fill('not an implemented preference');
      assert.match(
        await dialog(p).getByRole('status').filter({ hasText: 'No matching' }).innerText(),
        /No matching/,
      );
      await p.keyboard.press('Escape');
      assert.equal(await search.inputValue(), '');
      assert.equal(await dialog(p).isVisible(), true);
      await search.dispatchEvent('compositionstart');
      await search.fill('density');
      await search.dispatchEvent('keydown', { key: 'Enter', isComposing: true });
      assert.equal(await search.evaluate((n) => n === document.activeElement), true);
      await search.dispatchEvent('compositionend');
      assert.equal(await category(p, 'Appearance').getAttribute('aria-selected'), 'true');
      await p.keyboard.press('Enter');
      assert.equal(await radio(p, 'Compact').evaluate((n) => n === document.activeElement), true);
      const box = await dialog(p).boundingBox();
      assert.ok(box.x >= 0 && box.x + box.width <= 960 && box.y + box.height <= 640);
      assert.equal(await dialog(p).evaluate((n) => n.scrollWidth > n.clientWidth), false);
      await p.screenshot({ path: resolve(root, 'target/ui/preferences-search.png') });
      await button(p, 'Cancel').click();
      assert.deepEqual(await saved(p), [null, null, null]);
      assert.deepEqual((await observed(p)).revision, before.revision);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });

  test('preferences stage all pages and reset only the selected page while Apply advances each baseline', async () => {
    const p = await page({ units: null });
    try {
      const before = await observed(p);
      const bounds = await p.locator('.editor-center').boundingBox();
      await open(p);
      await radio(p, 'Dark').check();
      await category(p, 'Layout').click();
      await radio(p, 'Drafting').check();
      assert.equal(await p.locator('.workspace').getAttribute('data-properties-collapsed'), 'true');
      assert.deepEqual(await p.locator('.editor-center').boundingBox(), bounds);
      await category(p, 'Measurement units').click();
      await radio(p, 'in').check();
      assert.deepEqual(await saved(p), [null, null, null]);
      await button(p, 'Apply').click();
      const applied = await saved(p);
      assert.equal(JSON.parse(applied[0]).theme, 'dark');
      assert.deepEqual(JSON.parse(applied[1]), {
        version: 3,
        explorerWidth: 236,
        propertiesWidth: 304,
        ribbon: false,
        explorer: false,
        properties: true,
      });
      assert.equal(applied[2], 'in');
      await category(p, 'Appearance').click();
      await radio(p, 'Light').check();
      await category(p, 'Layout').click();
      await radio(p, 'Inspecting').check();
      await button(p, 'Cancel').click();
      assert.equal(await p.locator('html').getAttribute('data-theme'), 'dark');
      assert.equal(await p.locator('.workspace').getAttribute('data-properties-collapsed'), 'true');
      assert.deepEqual(await saved(p), applied);
      await open(p);
      await category(p, 'Layout').click();
      await button(p, 'Reset layout').click();
      await button(p, 'Cancel').click();
      assert.deepEqual(await saved(p), applied);
      await open(p);
      await category(p, 'Measurement units').click();
      await button(p, 'Reset measurement units').click();
      await button(p, 'OK').click();
      assert.deepEqual(await saved(p), [applied[0], applied[1], 'mm']);
      const after = await observed(p);
      for (const f of ['revision', 'scene', 'dirty', 'inspector_pending'])
        assert.deepEqual(after[f], before[f]);
      await reload(p);
      await open(p);
      await category(p, 'Measurement units').click();
      assert.equal(await radio(p, 'mm').isChecked(), true);
      await category(p, 'Layout').click();
      assert.equal(await radio(p, 'Drafting').isChecked(), true);
      await p.screenshot({ path: resolve(root, 'target/ui/preferences-layout-dark.png') });
      await button(p, 'Cancel').click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });

  test('invalid unfinished lengths block preference Apply before other baselines advance and Cancel preserves the draft', async () => {
    const p = await page();
    try {
      await p.locator('.tree-item[data-object="route:00000000000000000000000000000001"]').click();
      const field = p.locator(
        '[data-property="stroke_width"] :is(input:not([type="color"]),textarea)',
      );
      await field.waitFor();
      const original = await field.inputValue();
      await field.fill('unfinished length');
      await until(async () => !!(await observed(p)).inspector_pending);
      const before = await observed(p);
      const storage = await saved(p);
      await open(p);
      await radio(p, 'Dark').check();
      await category(p, 'Layout').click();
      await radio(p, 'Drafting').check();
      await category(p, 'Measurement units').click();
      await radio(p, 'in').check();
      await button(p, 'OK').click();
      assert.equal(await dialog(p).isVisible(), true);
      assert.match(await dialog(p).getByRole('alert').innerText(), /unfinished length/);
      assert.deepEqual(await saved(p), storage);
      await button(p, 'Cancel').click();
      assert.equal(await field.inputValue(), 'unfinished length');
      assert.equal(
        await p.locator('.workspace').getAttribute('data-properties-collapsed'),
        'false',
      );
      assert.equal(await p.locator('html').getAttribute('data-theme'), 'light');
      for (const f of ['revision', 'scene', 'dirty', 'inspector_pending'])
        assert.deepEqual((await observed(p))[f], before[f]);
      await field.press('Escape');
      await until(
        async () =>
          !(await observed(p)).inspector_pending && (await field.inputValue()) === original,
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });

  test('preferences preserve unsupported layout and units until page reset and report session-only writes', async () => {
    const p = await page({ units: null });
    try {
      const rawLayout = '{"version":9,"other":true}',
        rawUnits = 'future-unit';
      await p.evaluate(
        ([a, b]) => {
          localStorage.setItem('ecad.workspace-layout.v1', a);
          localStorage.setItem('ecad.length-unit', b);
        },
        [rawLayout, rawUnits],
      );
      await reload(p);
      await open(p);
      await category(p, 'Layout').click();
      assert.match(await dialog(p).innerText(), /retained/);
      await radio(p, 'Drafting').check();
      await button(p, 'Apply').click();
      assert.equal((await saved(p))[1], rawLayout);
      await category(p, 'Measurement units').click();
      await radio(p, 'in').check();
      await button(p, 'Apply').click();
      assert.equal((await saved(p))[2], rawUnits);
      await category(p, 'Layout').click();
      await button(p, 'Reset layout').click();
      await button(p, 'Cancel').click();
      assert.deepEqual(await saved(p), [null, rawLayout, rawUnits]);
      await open(p);
      await category(p, 'Layout').click();
      await button(p, 'Reset layout').click();
      await button(p, 'Apply').click();
      const repairedLayout = (await saved(p))[1];
      assert.equal(JSON.parse(repairedLayout).version, 3);
      await category(p, 'Measurement units').click();
      await button(p, 'Reset measurement units').click();
      await button(p, 'Apply').click();
      assert.deepEqual(await saved(p), [null, repairedLayout, 'mm']);
      await p.evaluate(() => {
        const original = Storage.prototype.setItem;
        Storage.prototype.setItem = function (k, v) {
          if (['ecad.workspace-layout.v1', 'ecad.length-unit'].includes(k))
            throw new DOMException('Full', 'QuotaExceededError');
          return original.call(this, k, v);
        };
      });
      await category(p, 'Layout').click();
      await radio(p, 'Drafting').check();
      await category(p, 'Measurement units').click();
      await radio(p, 'in').check();
      await button(p, 'Apply').click();
      assert.match(await dialog(p).innerText(), /session only/);
      await button(p, 'Cancel').click();
      assert.equal(await p.locator('.workspace').getAttribute('data-properties-collapsed'), 'true');
      assert.deepEqual(await saved(p), [null, repairedLayout, 'mm']);
      await open(p);
      await category(p, 'Measurement units').click();
      assert.equal(await radio(p, 'in').isChecked(), true);
      await button(p, 'Cancel').click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });

  test('layout storage commits preserve an open local preview and Cancel restores the latest external baseline', async () => {
    const seed = await page({ units: null });
    const browser = seed.context().browser();
    await seed.close();
    const context = await browser.newContext({ viewport: { width: 1360, height: 880 } });
    const p = await context.newPage(),
      peer = await context.newPage();
    try {
      for (const page of [p, peer]) {
        await page.goto('http://127.0.0.1:1421');
        await page.waitForFunction(() =>
          document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
        );
      }
      await open(p);
      await category(p, 'Layout').click();
      await radio(p, 'Drafting').check();
      await p.evaluate(() =>
        window.addEventListener('storage', (e) => {
          if (e.key === 'ecad.workspace-layout.v1') window.layoutStorageSeen = true;
        }),
      );
      // Separate browser shells resynchronise their shared input stream on reload.
      await reload(peer);
      await peer.getByRole('button', { name: 'Collapse explorer pane', exact: true }).click();
      await p.waitForFunction(() => window.layoutStorageSeen);
      assert.equal(await p.locator('.workspace').getAttribute('data-properties-collapsed'), 'true');
      assert.equal(await p.locator('.workspace').getAttribute('data-explorer-collapsed'), 'false');
      await button(p, 'Cancel').click();
      assert.equal(
        await p.locator('.workspace').getAttribute('data-properties-collapsed'),
        'false',
      );
      assert.equal(await p.locator('.workspace').getAttribute('data-explorer-collapsed'), 'true');
    } finally {
      await context.close();
    }
  });
}
