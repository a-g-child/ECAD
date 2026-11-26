/** Definition tree styling follows real selection, pending fields and exact draft history. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { clickCommand, menuCommand } from './command-surface.mjs';
import { openSymbolEditor } from './symbol-fixture.mjs';

export function registerDefinitionTrees({ page, until, root }) {
  const glyph = (row) => row.locator('svg.tree-icon').getAttribute('data-icon');
  const pressed = (row) => row.getAttribute('aria-pressed');
  const comfortable = async (p) => {
    await menuCommand(p, 'View', 'workspace.appearance');
    const d = p.getByRole('dialog', { name: 'Preferences', exact: true });
    await d.getByRole('radio', { name: 'Dark', exact: true }).check();
    await d.getByRole('radio', { name: 'Comfortable', exact: true }).check();
    await d.getByRole('button', { name: 'OK', exact: true }).click();
    await d.waitFor({ state: 'hidden' });
  };
  const ready = (p) =>
    until(
      async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
    );

  test('catalogue tree shares comfortable dark rows and exact revision keyboard selection', async () => {
    const p = await page({ electrical: false });
    try {
      await comfortable(p);
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await clickCommand(p, 'Symbol library');
      const d = p.getByRole('dialog', { name: 'Symbol library', exact: true });
      const tree = d.getByRole('tree', { name: 'Symbol categories and revisions', exact: true });
      const definition = tree.locator('summary[data-tree-key^="builtin:"]').first();
      await definition.waitFor();
      await d
        .getByRole('textbox', { name: 'Search symbol library', exact: true })
        .fill(await definition.getAttribute('title'));
      const revision = tree.locator('[data-revision]').first();
      await revision.waitFor();
      assert.equal((await revision.boundingBox()).height, 32);
      await revision.focus();
      await p.keyboard.press('Enter');
      await until(async () => (await revision.getAttribute('aria-selected')) === 'true');
      assert.equal(await revision.evaluate((n) => n === document.activeElement), true);
      assert.equal(await glyph(revision), 'revisions');
      const colors = await revision.evaluate((n) => [
        getComputedStyle(n).color,
        getComputedStyle(n.querySelector('svg')).color,
      ]);
      assert.equal(colors[0], colors[1]);
      await p.screenshot({ path: resolve(root, 'target/ui/catalogue-tree-dark.png') });
      await d.getByRole('button', { name: 'Close library', exact: true }).click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });

  test('template tree reflects paper table and cell selection with compact long names and exact undo', async () => {
    const p = await page({ electrical: false });
    try {
      await p.setViewportSize({ width: 960, height: 640 });
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await clickCommand(p, 'Drawing templates');
      const tree = p.locator('.template-structure');
      const paper = tree.locator('[data-template-paper]');
      await paper.waitFor();
      await ready(p);
      const center = await p.locator('.editor-center').boundingBox();
      assert.equal(await glyph(paper), 'sheet');
      assert.equal(await pressed(paper), 'true');
      const cell = tree.locator('[data-template-cell]').first();
      const id = await cell.getAttribute('data-template-cell');
      const row = tree.locator(`[data-template-cell="${id}"]`);
      const original = await row.getAttribute('title');
      await row.focus();
      await p.keyboard.press('Enter');
      await until(async () => (await pressed(row)) === 'true');
      assert.equal(await glyph(row), 'cell');
      assert.equal(await pressed(paper), 'false');
      const caption = p.getByRole('textbox', { name: 'Cell caption', exact: true });
      const long = 'Circuit <literal> · ' + 'Long caption '.repeat(14);
      await caption.fill(long);
      await p.getByRole('button', { name: 'Apply properties', exact: true }).click();
      await until(async () => (await row.getAttribute('title')) === long);
      assert.equal(await row.locator('.tree-label').textContent(), long);
      assert.equal(await row.locator('literal').count(), 0);
      assert.equal((await row.boundingBox()).height, 28);
      assert.equal(
        await row.locator('.tree-label').evaluate((n) => n.scrollWidth > n.clientWidth),
        true,
      );
      await comfortable(p);
      assert.equal((await row.boundingBox()).height, 32);
      assert.equal(await pressed(row), 'true');
      assert.deepEqual(await p.locator('.editor-center').boundingBox(), center);
      await clickCommand(p, 'Undo');
      await until(async () => (await row.getAttribute('title')) === original);
      assert.equal(await pressed(row), 'true');
      const table = tree.locator('[data-template-table]').first();
      await table.focus();
      await p.keyboard.press('Space');
      await until(async () => (await pressed(table)) === 'true');
      assert.equal(await glyph(table), 'table');
      assert.equal(await pressed(row), 'true');
      await paper.click();
      assert.equal(await pressed(paper), 'true');
      assert.equal(await pressed(row), 'false');
      await p.screenshot({ path: resolve(root, 'target/ui/template-tree-dark.png') });
      await clickCommand(p, 'Close template editor');
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });

  test('symbol tree keeps keyboard focus multi-selection and full pin names through property edits and undo', async () => {
    const p = await page({ electrical: false });
    try {
      await openSymbolEditor(p);
      await ready(p);
      const path = p.locator('[data-symbol-object^="artwork:"]').first();
      const pin = p.locator('[data-symbol-object^="pin:"]').first();
      const key = await pin.getAttribute('data-symbol-object');
      const row = p.locator(`[data-symbol-object="${key}"]`);
      assert.equal(await glyph(path), 'path');
      assert.equal(await glyph(row), 'pinPoint');
      await path.focus();
      await p.keyboard.press('Space');
      await until(async () => (await pressed(path)) === 'true');
      assert.equal(await path.evaluate((n) => n === document.activeElement), true);
      await row.click({ modifiers: ['Shift'] });
      await until(async () => (await pressed(row)) === 'true');
      assert.equal(await pressed(path), 'true');
      await row.click();
      const label = p.getByRole('textbox', { name: 'Pin label', exact: true });
      await label.waitFor();
      const original = await label.inputValue();
      const long = 'Pin <literal> ' + 'Long connection '.repeat(12);
      await label.fill(long);
      await p.getByRole('button', { name: 'Apply symbol properties', exact: true }).click();
      await until(async () => (await row.getAttribute('title')) === `Pin ${long}`);
      assert.equal(await row.locator('.tree-label').textContent(), `Pin ${long}`);
      assert.equal(await row.locator('literal').count(), 0);
      assert.equal((await row.boundingBox()).height, 28);
      await comfortable(p);
      assert.equal((await row.boundingBox()).height, 32);
      assert.equal(await pressed(row), 'true');
      await clickCommand(p, 'Undo');
      await until(async () => (await row.getAttribute('title')) === `Pin ${original}`);
      await row.focus();
      await p.keyboard.press('Enter');
      await until(async () => await row.evaluate((n) => n === document.activeElement));
      await p.screenshot({ path: resolve(root, 'target/ui/symbol-tree-dark.png') });
      await p.getByRole('button', { name: 'Discard symbol draft', exact: true }).click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
