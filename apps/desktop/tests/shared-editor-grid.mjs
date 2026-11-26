import { openSymbolEditor } from './symbol-fixture.mjs';
/** Shared grid contexts retain independent preferences and resolve local geometry through Rust. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { clickCommand } from './command-surface.mjs';
export function registerSharedEditorGrid({ page, until, project, replaceProject, baseline, root }) {
  test('Sheet template and symbol editors share grid controls with independent spacing and exact snapped history', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    const snapshot = () =>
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
    const toggle = p.locator('.statusbar [data-action="drawing.grid.toggle"]');
    const settings = p.getByRole('dialog', { name: 'Drawing grid settings', exact: true });
    const tabs = p.getByRole('tablist', { name: 'Open visual editors' });
    const sheetKey = await tabs.locator('[aria-selected="true"]').getAttribute('data-editor-key');
    const configure = async (spacing) => {
      await toggle.click({ button: 'right' });
      await settings.waitFor();
      await settings.getByRole('textbox', { name: /Grid spacing/ }).fill(spacing);
      await settings.getByRole('checkbox', { name: 'Snap to grid', exact: true }).check();
      await settings.getByRole('radio', { name: 'Lines', exact: true }).check();
      await settings.getByRole('button', { name: 'Apply grid settings', exact: true }).click();
      await settings.waitFor({ state: 'hidden' });
    };
    const screen = (svg, x, y) =>
      svg.evaluate(
        (svg, [x, y]) => {
          const p = new DOMPoint(x, y).matrixTransform(svg.getScreenCTM());
          return { x: p.x, y: p.y };
        },
        [x, y],
      );
    const line = async (svg, a, b) => {
      const start = await screen(svg, ...a),
        end = await screen(svg, ...b);
      await p.mouse.click(start.x, start.y);
      await p.mouse.move(end.x, end.y);
      await p.mouse.click(end.x, end.y);
    };
    const activate = async (key) => {
      await tabs.locator(`[role="tab"][data-editor-key="${key}"]`).click();
      await until(async () => !(await toggle.isDisabled()));
    };
    const before = await snapshot();
    await configure('2 mm');
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await openSymbolEditor(p);
    const symbol = p.locator('#symbol-editor-panel svg.symbol-preview');
    await symbol.waitFor();
    const symbolKey = await tabs.locator('[aria-selected="true"]').getAttribute('data-editor-key');
    await until(async () => (await symbol.locator('[data-grid-spacing="1000"]').count()) === 1);
    await configure('3 mm');
    const initial = await snapshot();
    await p.getByRole('button', { name: 'Draw symbol line', exact: true }).click();
    await p.locator('#symbol-editor-panel[data-tool="line"]').waitFor();
    await line(symbol, [2.95, 12.05], [14.95, 18.05]);
    await until(
      async () =>
        (await snapshot()).symbol_editor.strokes.length ===
        initial.symbol_editor.strokes.length + 1,
    );
    assert.deepEqual((await snapshot()).symbol_editor.strokes.at(-1), [
      ['3000', '12000'],
      ['15000', '18000'],
    ]);
    await p.locator('.quick-access [data-action="document.undo"]').click();
    await until(
      async () =>
        (await snapshot()).symbol_editor.strokes.length === initial.symbol_editor.strokes.length,
    );
    await p.locator('.quick-access [data-action="document.redo"]').click();
    await until(
      async () =>
        (await snapshot()).symbol_editor.strokes.length ===
        initial.symbol_editor.strokes.length + 1,
    );
    await activate(sheetKey);
    assert.equal(
      await p.locator('svg.drawing [data-grid-spacing]').getAttribute('data-grid-spacing'),
      '2000',
    );
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await p.getByRole('button', { name: 'Drawing templates', exact: true }).click();
    await p.getByRole('region', { name: 'Drawing template editor', exact: true }).waitFor();
    await clickCommand(p, 'New template');
    await p.waitForFunction(
      () => document.querySelector('.status-message')?.textContent === 'New template draft',
    );
    const template = p.locator('svg.template-preview');
    const templateKey = await tabs
      .locator('[aria-selected="true"]')
      .getAttribute('data-editor-key');
    await configure('4 mm');
    await p.getByRole('button', { name: 'Draw template line', exact: true }).click();
    await template.locator(':scope[data-artwork-tool="line"]').waitFor();
    await line(template, [40.05, 40.05], [79.95, 59.95]);
    await until(
      async () => (await template.locator('[data-template-graphic] polyline').count()) === 1,
    );
    assert.equal(
      await template.locator('[data-template-graphic] polyline').getAttribute('points'),
      '40,40 80,60',
    );
    await p.locator('.quick-access [data-action="document.undo"]').click();
    await until(
      async () => (await template.locator('[data-template-graphic] polyline').count()) === 0,
    );
    await p.locator('.quick-access [data-action="document.redo"]').click();
    await until(
      async () => (await template.locator('[data-template-graphic] polyline').count()) === 1,
    );
    await activate(symbolKey);
    assert.equal(
      await symbol.locator('[data-grid-spacing]').getAttribute('data-grid-spacing'),
      '3000',
    );
    await activate(templateKey);
    assert.equal(
      await template.locator('[data-grid-spacing]').getAttribute('data-grid-spacing'),
      '4000',
    );
    await p.screenshot({ path: resolve(root, 'target/ui/shared-editor-grid.png') });
    await activate(sheetKey);
    assert.equal(
      await p.locator('svg.drawing [data-grid-spacing]').getAttribute('data-grid-spacing'),
      '2000',
    );
    assert.deepEqual((await snapshot()).revision, before.revision);
    assert.deepEqual((await snapshot()).scene, before.scene);
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
}
