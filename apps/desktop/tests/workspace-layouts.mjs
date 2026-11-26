/** Remembered layouts remain presentation, with exact draft and native storage failure behavior. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { clickCommand } from './command-surface.mjs';
import { openSymbolEditor } from './symbol-fixture.mjs';
export function registerWorkspaceLayouts({ page, until, root }) {
  const key = 'ecad.workspace-layout.v1';
  const view = (p) =>
    p.locator('.menubar .menu').filter({ has: p.locator('summary', { hasText: /^View$/ }) });
  const command = async (p, name) => {
    await view(p).locator('summary').click();
    await view(p).getByRole('button', { name, exact: true }).click();
    await until(
      async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
    );
  };
  const snapshot = (p) =>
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
  const reload = async (p) => {
    await p.reload();
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
  };
  const state = (p) =>
    p
      .locator('.workspace')
      .evaluate((node) => [node.dataset.explorerCollapsed, node.dataset.propertiesCollapsed]);
  test('workspace layouts remember pointer and keyboard pane widths and reset both', async () => {
    const p = await page();
    try {
      await p.setViewportSize({ width: 960, height: 640 });
      const before = await snapshot(p);
      const explorer = p.getByRole('separator', { name: 'Resize explorer pane' });
      const properties = p.getByRole('separator', { name: 'Resize properties pane' });
      const width = async (selector) => (await p.locator(selector).boundingBox()).width;
      const edge = await explorer.boundingBox();
      await p.mouse.move(edge.x + 3, edge.y + 50);
      await p.mouse.down();
      await p.mouse.move(edge.x + 43, edge.y + 50);
      await p.mouse.up();
      assert.equal(await width('.project-pane'), 276);
      await properties.press('ArrowLeft');
      assert.equal(await width('.inspector-pane'), 312);
      await reload(p);
      assert.equal(await width('.project-pane'), 276);
      assert.equal(await width('.inspector-pane'), 312);
      await properties.press('End');
      assert.equal(await width('.inspector-pane'), 400);
      await command(p, 'Reset workspace layout');
      assert.equal(await width('.project-pane'), 236);
      assert.equal(await width('.inspector-pane'), 304);
      const after = await snapshot(p);
      for (const field of ['revision', 'dirty', 'scene'])
        assert.deepEqual(after[field], before[field]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('tab-only ribbon frees canvas space, restores across reload and opens a tab by keyboard', async () => {
    const p = await page();
    try {
      await p.setViewportSize({ width: 960, height: 640 });
      const legacy = '{"version":1,"explorer":false,"properties":true}';
      await p.evaluate(([key, value]) => localStorage.setItem(key, value), [key, legacy]);
      await reload(p);
      const toggle = p.locator('.ribbon-toggle');
      const top = async () => (await p.locator('.project-pane').boundingBox()).y;
      const expanded = await top();
      const before = await snapshot(p);
      assert.equal(await toggle.getAttribute('aria-expanded'), 'true');
      assert.equal(await p.evaluate((key) => localStorage.getItem(key), key), legacy);
      await toggle.focus();
      await toggle.press('Enter');
      await until(async () => (await toggle.getAttribute('aria-expanded')) === 'false');
      assert.equal(await p.locator('.ribbon-body').isVisible(), false);
      assert.equal(expanded - (await top()), 68);
      assert.equal(await p.locator('.header-search').isVisible(), true);
      await reload(p);
      assert.equal(await toggle.getAttribute('aria-expanded'), 'false');
      assert.deepEqual(await state(p), ['false', 'true']);
      const drawing = p.getByRole('tab', { name: 'Drawing', exact: true });
      await drawing.focus();
      await drawing.press('ArrowRight');
      const library = p.getByRole('tab', { name: 'Library', exact: true });
      assert.equal(await library.getAttribute('aria-selected'), 'true');
      await library.press('Enter');
      await p.getByRole('tabpanel', { name: 'Library', exact: true }).waitFor();
      assert.equal(await top(), expanded);
      await toggle.click();
      await until(async () => (await toggle.getAttribute('aria-expanded')) === 'false');
      await command(p, 'Reset workspace layout');
      assert.equal(await toggle.getAttribute('aria-expanded'), 'true');
      const after = await snapshot(p);
      for (const field of ['revision', 'dirty', 'scene'])
        assert.deepEqual(after[field], before[field]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('workspace layouts preserve pending sheet fields and history, persist manual choices and restore canvas space', async () => {
    const p = await page();
    await p.setViewportSize({ width: 960, height: 640 });
    await p.locator('.tree-item[data-object="label:00000000000000000000000000000001"]').click();
    const font = p.getByRole('textbox', { name: 'Font family', exact: true });
    const original = await font.inputValue();
    await font.fill('Layout draft stays unfinished');
    await until(async () => !!(await snapshot(p)).inspector_pending);
    const before = await snapshot(p),
      width = (await p.locator('.drawing-tabs').boundingBox()).width;
    const camera = (await p.locator('svg.drawing').getAttribute('viewBox')).split(' ').map(Number);
    await command(p, 'Drafting layout');
    assert.deepEqual(await state(p), ['false', 'true']);
    assert.ok((await p.locator('.drawing-tabs').boundingBox()).width >= width + 270);
    assert.equal(await font.isVisible(), false);
    assert.equal(
      await p.locator('[data-action="workspace.layout.drafting"]').getAttribute('aria-pressed'),
      'true',
    );
    await p.screenshot({ path: resolve(root, 'target/ui/layout-drafting.png') });
    await command(p, 'Inspecting layout');
    assert.equal(await font.inputValue(), 'Layout draft stays unfinished');
    const after = await snapshot(p);
    for (const field of ['revision', 'scene', 'inspector_pending', 'dirty'])
      assert.deepEqual(after[field], before[field]);
    assert.deepEqual(
      (await p.locator('svg.drawing').getAttribute('viewBox')).split(' ').map(Number),
      camera,
    );
    await font.dispatchEvent('compositionstart');
    assert.equal(await p.locator('[data-action="workspace.layout.drafting"]').isDisabled(), true);
    await font.dispatchEvent('compositionend');
    await font.press('Escape');
    await until(async () => !(await snapshot(p)).inspector_pending);
    assert.equal(await font.inputValue(), original);
    await p.locator('.canvas').focus();
    await p.keyboard.press('ControlOrMeta+Shift+p');
    await p.getByRole('textbox', { name: 'Search commands', exact: true }).fill('Drafting layout');
    await p.locator('.palette-item').filter({ hasText: 'Drafting layout' }).click();
    await until(async () => (await state(p))[1] === 'true');
    await reload(p);
    assert.deepEqual(await state(p), ['false', 'true']);
    await p.getByRole('button', { name: 'Collapse explorer pane', exact: true }).click();
    await until(async () => (await state(p))[0] === 'true');
    await reload(p);
    assert.deepEqual(await state(p), ['true', 'true']);
    await command(p, 'Reset workspace layout');
    assert.deepEqual(await state(p), ['false', 'false']);
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('workspace layouts share the real template and symbol shell and guard pending definition fields', async () => {
    const p = await page();
    await command(p, 'Drafting layout');
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await clickCommand(p, 'Drawing templates');
    const template = p.getByRole('tabpanel', { name: 'Template', exact: true });
    await template.waitFor();
    assert.deepEqual(await state(p), ['false', 'true']);
    await command(p, 'Inspecting layout');
    const name = p.getByRole('textbox', { name: 'Template name', exact: true });
    await name.fill('');
    assert.equal(await p.locator('[data-action="workspace.layout.drafting"]').isDisabled(), true);
    await name.press('Escape');
    await until(
      async () => await p.locator('[data-action="workspace.layout.drafting"]').isEnabled(),
    );
    await clickCommand(p, 'Close template editor', template);
    await openSymbolEditor(p);
    const before = await snapshot(p);
    await command(p, 'Drafting layout');
    assert.deepEqual(await state(p), ['false', 'true']);
    await command(p, 'Inspecting layout');
    const after = await snapshot(p);
    assert.deepEqual(after.symbol_editor, before.symbol_editor);
    assert.deepEqual(after.revision, before.revision);
    await clickCommand(
      p,
      'Discard symbol draft',
      p.getByRole('tabpanel', { name: 'Symbol', exact: true }),
    );
    await p.getByRole('region', { name: 'Drawing sheet editor', exact: true }).waitFor();
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('workspace layouts retain corrupt preferences until reset and report failed storage writes', async () => {
    const p = await page();
    for (const raw of [
      '{bad',
      '{"version":2,"explorer":true,"properties":true}',
      '{"version":1,"explorer":"false","properties":false}',
    ]) {
      await p.evaluate(({ key, raw }) => localStorage.setItem(key, raw), { key, raw });
      await reload(p);
      assert.deepEqual(await state(p), ['false', 'false']);
      await command(p, 'Drafting layout');
      assert.equal(await p.evaluate((key) => localStorage.getItem(key), key), raw);
      assert.match(await p.locator('[data-layout-note]').textContent(), /retained/);
      await command(p, 'Reset workspace layout');
      assert.deepEqual(await p.evaluate((key) => JSON.parse(localStorage.getItem(key)), key), {
        version: 3,
        explorerWidth: 236,
        propertiesWidth: 304,
        ribbon: false,
        explorer: false,
        properties: false,
      });
    }
    await p.evaluate(() => {
      const original = Storage.prototype.setItem;
      Storage.prototype.setItem = function (key, value) {
        if (key === 'ecad.workspace-layout.v1')
          throw new DOMException('No space', 'QuotaExceededError');
        return original.call(this, key, value);
      };
    });
    await command(p, 'Drafting layout');
    assert.deepEqual(await state(p), ['false', 'true']);
    assert.match(await p.locator('[data-layout-note]').textContent(), /session only/);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
