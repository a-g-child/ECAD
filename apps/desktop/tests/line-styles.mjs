/** Real Rust-backed pattern edits verify rendering, default inheritance and exact editor history. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { clickCommand } from './command-surface.mjs';
import { openSymbolEditor } from './symbol-fixture.mjs';
export function registerLineStyles({ page, until, pressAction, button, project, replaceProject }) {
  test('line styles on sheet routes inherit defaults and retain explicit solid through save and undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page();
    const route = 'route:00000000000000000000000000000001';
    const ink = p.locator(`svg [data-object="${route}"] .ink`);
    try {
      await p.locator(`.tree-item[data-object="${route}"]`).click();
      const style = p.getByRole('combobox', { name: 'Line style', exact: true });
      await style.selectOption('dashed');
      await style.press('Enter');
      await until(async () => (await ink.getAttribute('stroke-dasharray')) === '3 1.5');
      await pressAction(p, 'Undo', 'Undo complete');
      assert.equal(await ink.getAttribute('stroke-dasharray'), 'none');
      await pressAction(p, 'Redo', 'Redo complete');
      assert.equal(await ink.getAttribute('stroke-dasharray'), '3 1.5');
      await pressAction(p, 'Save project', 'Project saved');
      assert.equal(
        JSON.parse(await readFile(project(), 'utf8')).drawing.routes[0].appearance.overrides
          .line_pattern,
        'dashed',
      );
      await style.selectOption('__inherit');
      await style.press('Enter');
      await until(async () => (await ink.getAttribute('stroke-dasharray')) === 'none');
      await clickCommand(p, 'Drawing defaults and styles');
      const defaults = p.getByRole('dialog', { name: 'Drawing defaults', exact: true });
      await defaults
        .getByRole('combobox', { name: 'Default line style', exact: true })
        .selectOption('dotted');
      await defaults.getByRole('button', { name: 'Apply defaults', exact: true }).click();
      await until(async () => (await ink.getAttribute('stroke-dasharray')) === '0 2');
      await style.selectOption('solid');
      await style.press('Enter');
      await until(async () => (await ink.getAttribute('stroke-dasharray')) === 'none');
      await pressAction(p, 'Undo', 'Undo complete');
      assert.equal(await ink.getAttribute('stroke-dasharray'), '0 2');
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('line styles on symbol artwork render and undo through the existing property transaction', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page({ electrical: false });
    try {
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await openSymbolEditor(p);
      await p.getByRole('button', { name: 'Path 1', exact: true }).click();
      const style = p.getByRole('combobox', { name: 'Line style', exact: true });
      const ink = p.locator('#symbol-editor-panel .symbol-stroke[data-symbol-artwork]').first();
      await style.selectOption('dash_dot');
      await style.press('ControlOrMeta+Enter');
      await until(async () => (await ink.getAttribute('stroke-dasharray')) === '1.5 0.75 0 0.75');
      assert.equal(
        await p
          .locator('#symbol-editor-panel .symbol-path-hit')
          .first()
          .getAttribute('stroke-dasharray'),
        'none',
      );
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await ink.getAttribute('stroke-dasharray')) === 'none');
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(async () => (await ink.getAttribute('stroke-dasharray')) !== 'none');
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('line styles on template artwork render and undo with the complete graphic', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page({ electrical: false });
    try {
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await button(p, 'Drawing templates').click();
      const editor = p.getByRole('region', { name: 'Drawing template editor', exact: true });
      await editor.waitFor();
      await clickCommand(p, 'New template');
      await clickCommand(p, 'Template text and graphics');
      await editor.getByRole('button', { name: 'Add rectangle', exact: true }).click();
      const style = editor.getByRole('combobox', { name: 'Line style', exact: true });
      await style.selectOption('dotted');
      await editor.getByRole('button', { name: 'Apply properties', exact: true }).click();
      const ink = editor.locator('svg [data-template-graphic] rect').first();
      await until(async () => (await ink.getAttribute('stroke-dasharray')) === '0 1');
      await clickCommand(p, 'Undo');
      await until(async () => (await ink.count()) === 0);
      await clickCommand(p, 'Redo');
      await until(async () => (await ink.getAttribute('stroke-dasharray')) === '0 1');
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
