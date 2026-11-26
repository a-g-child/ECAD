/** Workspace pin preferences and real Rust action dispatch share one captured command surface. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerRibbonPins({ page, until, root }) {
  const key = 'ecad.ribbon-pins.v1';
  const group = (p) => p.locator('[data-ribbon-group="drawing.arrange"]');
  const menu = (p) => p.getByRole('dialog', { name: 'Arrange commands', exact: true });
  const open = async (p) => {
    await group(p).getByRole('button', { name: 'Arrange commands', exact: true }).click();
    await menu(p).waitFor();
  };
  const preference = (p, name) => menu(p).getByRole('button', { name, exact: true });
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
  const pins = (p) =>
    group(p)
      .locator('.ribbon-commands > button')
      .evaluateAll((buttons) => buttons.map((b) => b.dataset.action));
  const defaults = [
    'drawing.selection.move',
    'drawing.selection.rotate',
    'drawing.selection.mirror',
  ];
  const saved = (p) => p.evaluate((key) => JSON.parse(localStorage.getItem(key)), key);
  const close = async (p) => {
    await p.keyboard.press('Escape');
    await menu(p).waitFor({ state: 'hidden' });
  };
  test('Arrange pins customize without selection or document edits, persist order and retain narrow overflow', async () => {
    const p = await page();
    const before = await observed(p),
      bounds = await p.locator('.editor-center').boundingBox();
    assert.deepEqual(await pins(p), defaults);
    await open(p);
    assert.equal(
      await menu(p).locator('[data-action="drawing.selection.move"]').isDisabled(),
      true,
    );
    assert.equal(await menu(p).locator('.ribbon-command-help, .ribbon-command-reason').count(), 0);
    assert.equal(await menu(p).locator('.settings-note').innerText(), '');
    const move = menu(p).locator('[data-action="drawing.selection.move"]');
    assert.match(await move.getAttribute('title'), /Select an object first/);
    assert.match(await move.getAttribute('aria-description'), /Select an object first/);
    assert.ok((await menu(p).boundingBox()).width <= 340);
    assert.ok((await move.boundingBox()).height <= 36);
    assert.equal(await preference(p, 'Pin Align').isEnabled(), true);
    await preference(p, 'Pin Align').focus();
    await p.keyboard.press('Space');
    assert.equal(await menu(p).isVisible(), true);
    assert.equal(await preference(p, 'Unpin Align').getAttribute('aria-pressed'), 'true');
    await preference(p, 'Pin Distribute').click();
    assert.equal((await pins(p)).length, 4);
    assert.match(
      await menu(p).locator('.command-menu-heading').getAttribute('title'),
      /additional pinned command/,
    );
    await preference(p, 'Move Distribute earlier').click();
    assert.equal((await pins(p))[3], 'drawing.selection.distribute');
    assert.deepEqual(await p.locator('.editor-center').boundingBox(), bounds);
    assert.deepEqual((await observed(p)).revision, before.revision);
    await close(p);
    assert.equal(
      await group(p)
        .getByRole('button', { name: 'Arrange commands', exact: true })
        .evaluate((n) => document.activeElement === n),
      true,
    );
    await p.reload();
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
    assert.equal((await pins(p))[3], 'drawing.selection.distribute');
    await p.setViewportSize({ width: 960, height: 640 });
    const drawing = p.getByRole('tabpanel', { name: 'Drawing', exact: true });
    assert.equal(await drawing.evaluate((n) => n.scrollWidth > n.clientWidth), false);
    assert.equal((await p.locator('.ribbon').boundingBox()).height, 96);
    await open(p);
    await mkdir(resolve(root, 'target/ui'), { recursive: true });
    await p.screenshot({ path: resolve(root, 'target/ui/ribbon-arrange-pins.png') });
    await preference(p, 'Unpin Align').click();
    await preference(p, 'Unpin Distribute').click();
    for (const name of ['Move', 'Rotate', 'Mirror']) await preference(p, `Unpin ${name}`).click();
    assert.equal((await pins(p)).length, 0);
    assert.equal(
      await group(p).getByRole('button', { name: 'Arrange commands', exact: true }).isEnabled(),
      true,
    );
    await preference(p, 'Reset Arrange pins').click();
    assert.deepEqual(await pins(p), defaults);
    assert.deepEqual((await observed(p)).revision, before.revision);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('Arrange command dispatch uses the captured selection and ordinary exact undo', async () => {
    const p = await page();
    await p.locator('.tree-item[data-object="label:00000000000000000000000000000001"]').click();
    await until(
      async () => !(await group(p).locator('[data-action="drawing.selection.move"]').isDisabled()),
    );
    const before = await observed(p);
    await open(p);
    await preference(p, 'Unpin Move').click();
    assert.equal(await group(p).locator('[data-action="drawing.selection.move"]').count(), 0);
    const move = menu(p).locator('[data-action="drawing.selection.move"]');
    assert.match(await move.textContent(), /M/);
    assert.match(await move.textContent(), /Move/);
    await move.click();
    await menu(p).waitFor({ state: 'hidden' });
    const x = p.getByRole('textbox', { name: 'Move X (µm)', exact: true });
    await x.waitFor();
    await x.fill('1000');
    const apply = p.getByRole('button', { name: 'Apply', exact: true });
    await until(async () => await apply.isEnabled());
    await apply.click();
    await until(
      async () => JSON.stringify((await observed(p)).revision) !== JSON.stringify(before.revision),
    );
    assert.notDeepEqual((await observed(p)).scene, before.scene);
    await p.locator('.quick-access [data-action="document.undo"]').click();
    await until(
      async () => JSON.stringify((await observed(p)).scene) === JSON.stringify(before.scene),
    );
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('Arrange customization preserves pending text and composition, and is discoverable from View and search', async () => {
    const p = await page();
    await p.locator('.tree-item[data-object="label:00000000000000000000000000000001"]').click();
    const font = p.getByRole('textbox', { name: 'Font family', exact: true });
    const original = await font.inputValue();
    await font.fill('Pending ribbon customization text');
    const before = await observed(p);
    const view = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: /^View$/ }) });
    await view.locator('summary').click();
    await view.getByRole('button', { name: 'Customize drawing ribbon…', exact: true }).click();
    await menu(p).waitFor();
    await preference(p, 'Pin Align').click();
    const retained = await observed(p);
    assert.deepEqual(retained.revision, before.revision);
    assert.deepEqual(retained.inspector_pending, before.inspector_pending);
    assert.deepEqual(retained.scene, before.scene);
    assert.equal(await font.inputValue(), 'Pending ribbon customization text');
    await close(p);
    await font.dispatchEvent('compositionstart');
    assert.equal(
      await group(p).getByRole('button', { name: 'Arrange commands', exact: true }).isDisabled(),
      true,
    );
    assert.equal(
      await view
        .getByRole('button', {
          name: 'Customize drawing ribbon…',
          exact: true,
          includeHidden: true,
        })
        .isDisabled(),
      true,
    );
    await font.dispatchEvent('compositionend');
    assert.equal(
      await group(p).getByRole('button', { name: 'Arrange commands', exact: true }).isEnabled(),
      true,
    );
    await font.press('Escape');
    await until(async () => (await font.inputValue()) === original);
    await p.locator('.canvas').focus();
    await p.keyboard.press(`${process.platform === 'darwin' ? 'Meta' : 'Control'}+Shift+p`);
    await p
      .getByRole('textbox', { name: 'Search commands', exact: true })
      .fill('Customize drawing ribbon');
    await p
      .locator('.palette-results button')
      .filter({ hasText: 'Customize drawing ribbon' })
      .click();
    await menu(p).waitFor();
    await close(p);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('Arrange preferences retain unknown pins and groups, reject malformed formats and report session-only storage', async () => {
    const p = await page();
    const initial = {
      version: 1,
      groups: {
        'drawing.arrange': ['drawing.selection.move', 'future.action', 'drawing.selection.align'],
        'future.group': ['future.other'],
      },
    };
    await p.evaluate(({ key, value }) => localStorage.setItem(key, JSON.stringify(value)), {
      key,
      value: initial,
    });
    await p.reload();
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
    await open(p);
    assert.match(await menu(p).textContent(), /future.action/);
    await preference(p, 'Pin Rotate').click();
    const updated = await saved(p);
    assert.deepEqual(updated.groups['future.group'], initial.groups['future.group']);
    assert.ok(updated.groups['drawing.arrange'].includes('future.action'));
    await close(p);
    const atLimit = {
      version: 1,
      groups: { 'drawing.arrange': Array.from({ length: 100 }, (_, i) => `future.${i}`) },
    };
    await p.evaluate(({ key, value }) => localStorage.setItem(key, JSON.stringify(value)), {
      key,
      value: atLimit,
    });
    await p.reload();
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
    await open(p);
    await preference(p, 'Pin Align').click();
    assert.deepEqual(await saved(p), atLimit);
    assert.match(await menu(p).textContent(), /Existing preferences were kept/);
    await close(p);
    for (const raw of [
      '{invalid',
      JSON.stringify({ version: 2, groups: {} }),
      JSON.stringify({
        version: 1,
        groups: { 'drawing.arrange': ['drawing.selection.move', 'drawing.selection.move'] },
      }),
    ]) {
      await p.evaluate(({ key, raw }) => localStorage.setItem(key, raw), { key, raw });
      await p.reload();
      await p.waitForFunction(() =>
        document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
      );
      await open(p);
      assert.equal(await preference(p, 'Pin Align').isDisabled(), true);
      assert.match(await menu(p).textContent(), /Stored data has been retained/);
      assert.equal(await p.evaluate((key) => localStorage.getItem(key), key), raw);
      await close(p);
    }
    await open(p);
    await preference(p, 'Reset ribbon preferences').click();
    assert.deepEqual(await pins(p), defaults);
    assert.deepEqual(await saved(p), { version: 1, groups: {} });
    await p.evaluate(() => {
      Storage.prototype.setItem = function () {
        throw new DOMException('Full', 'QuotaExceededError');
      };
    });
    await preference(p, 'Pin Align').click();
    assert.match(await menu(p).textContent(), /session only/);
    assert.equal((await pins(p)).length, 4);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('Ribbon icons are checked and Delete and Close have distinct silhouettes', async () => {
    const p = await page();
    const result = await p.evaluate(async () => {
      const { icon } = await import('/src/shared/controls/ui.ts');
      const { iconPaths } = await import('/src/shared/controls/icons.ts');
      const rejected = ['unknown-command', 'toString'].every((name) => {
        try {
          icon(name);
          return false;
        } catch {
          return true;
        }
      });
      return {
        rejected,
        missing: [...document.querySelectorAll('.ribbon svg[data-icon]')]
          .map((n) => n.dataset.icon)
          .filter((name) => !Object.hasOwn(iconPaths, name)),
        paths: ['delete', 'close', 'properties'].map((name) =>
          icon(name).querySelector('path').getAttribute('d'),
        ),
      };
    });
    assert.equal(
      await p
        .locator('#ribbon-panel-drawing [data-action="drawing.selection.delete"] svg')
        .getAttribute('data-icon'),
      'delete',
    );
    assert.equal(
      await p
        .locator('#ribbon-panel-symbol [data-action="symbol.close"] svg')
        .getAttribute('data-icon'),
      'close',
    );
    assert.equal(result.rejected, true);
    assert.deepEqual(result.missing, []);
    assert.equal(new Set(result.paths).size, 3);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
