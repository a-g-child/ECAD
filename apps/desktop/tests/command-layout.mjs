/** Compact editor groups preserve bounds and use shared action/menu presentation. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { clickCommand } from './command-surface.mjs';

export function registerCommandLayout({ page, until, root }) {
  const label = 'label:00000000000000000000000000000001';
  const groups = (panel) =>
    panel.locator(':scope > .ribbon-group').evaluateAll((nodes) =>
      nodes.map((node) => {
        const box = node.getBoundingClientRect();
        return { title: node.getAttribute('aria-label'), x: box.x, width: box.width };
      }),
    );
  const ready = (p) =>
    until(
      async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
    );
  test('sheet and template command groups fit the narrow workspace and keep contextual geometry stable', async () => {
    const p = await page();
    await p.setViewportSize({ width: 960, height: 640 });
    const drawing = p.getByRole('tabpanel', { name: 'Drawing', exact: true });
    const original = await groups(drawing);
    assert.deepEqual(
      original.map((group) => group.title),
      ['Selection', 'Insert', 'Draw', 'Arrange', 'Electrical', 'View'],
    );
    assert.equal(await drawing.evaluate((node) => node.scrollWidth > node.clientWidth), false);
    assert.equal(await p.locator('header .header-search').isVisible(), true);
    const center = await p.locator('.editor-center').boundingBox();
    assert.equal(await p.locator('.drawing-tabs .sheet-selector').count(), 0);
    assert.equal(
      await p
        .getByRole('complementary', { name: 'Project explorer', exact: true })
        .getByRole('combobox', { name: 'Open project sheet', exact: true })
        .count(),
      0,
    );
    assert.equal(
      await drawing.locator('[data-action="document.undo"],[data-action="document.redo"]').count(),
      0,
    );
    await p.screenshot({ path: resolve(root, 'target/ui/commands-sheet.png') });
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await clickCommand(p, 'Drawing templates');
    const template = p.getByRole('tabpanel', { name: 'Template', exact: true });
    await template.waitFor();
    await ready(p);
    const current = await groups(template);
    assert.deepEqual(
      current.map((group) => group.title),
      ['Selection', 'Insert', 'Draw', 'Arrange', 'Tables', 'View'],
    );
    assert.deepEqual(
      current.map(({ x, width }) => ({ x, width })),
      original.map(({ x, width }) => ({ x, width })),
    );
    assert.deepEqual(await p.locator('.editor-center').boundingBox(), center);
    assert.equal(await template.evaluate((node) => node.scrollWidth > node.clientWidth), false);
    assert.equal(
      await template
        .locator(
          '[data-action="document.save"],[data-action="document.undo"],[data-action="document.redo"]',
        )
        .count(),
      0,
    );
    const table = template.getByRole('group', { name: 'Tables', exact: true });
    const before = await table.boundingBox();
    await p.locator('.template-structure [data-template-cell]').first().click();
    await until(
      async () =>
        !(await table
          .getByRole('button', { name: 'Split title-block cell', exact: true })
          .isDisabled()),
    );
    assert.deepEqual(await table.boundingBox(), before);
    assert.equal((await p.locator('.ribbon').boundingBox()).height, 96);
    await p.screenshot({ path: resolve(root, 'target/ui/commands-template.png') });
    await clickCommand(p, 'Close template editor', template);
    await p.getByRole('region', { name: 'Drawing sheet editor', exact: true }).waitFor();
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('management dialogs preserve pending text, dismiss with Escape and display effective shortcut data', async () => {
    const p = await page();
    await p.locator(`.tree-item[data-object="${label}"]`).click();
    const font = p.getByRole('textbox', { name: 'Font family', exact: true });
    const original = await font.inputValue();
    await font.fill('Retained while reviewing commands');
    const undo = await p.locator('.quick-access [data-action="document.undo"]').isDisabled();
    const trigger = p.getByRole('button', { name: 'Drawing actions', exact: true });
    await trigger.click();
    const menu = p.getByRole('dialog', { name: 'Drawing actions', exact: true });
    await menu.waitFor();
    assert.equal(await p.locator('.quick-access [data-action="document.undo"]').isDisabled(), undo);
    await p.keyboard.press('Escape');
    await menu.waitFor({ state: 'hidden' });
    assert.equal(await trigger.evaluate((node) => document.activeElement === node), true);
    assert.equal(await font.inputValue(), 'Retained while reviewing commands');
    await font.press('Escape');
    await until(async () => (await font.inputValue()) === original);
    const presentation = await p.evaluate(async () => {
      const { updateActionControls } = await import('/src/workspace/action-controls.ts');
      const host = document.createElement('div');
      const button = document.createElement('button');
      button.dataset.action = 'selection.properties';
      button.dataset.shortcutLabel = 'true';
      button.setAttribute('aria-label', 'Properties');
      host.append(button);
      const row = {
        id: 'selection.properties',
        label: 'Properties',
        enabled: true,
        reason: null,
        shortcuts: ['Alt+P'],
      };
      updateActionControls(host, [row], (_, enabled) => enabled, false, false);
      const mapped = { label: button.getAttribute('aria-label'), hint: button.title };
      row.shortcuts = [];
      updateActionControls(host, [row], (_, enabled) => enabled, false, false);
      return { mapped, unbound: button.getAttribute('aria-label') };
    });
    assert.equal(presentation.mapped.label, 'Properties · Alt+P');
    assert.match(presentation.mapped.hint, /Alt\+P/);
    assert.equal(presentation.unbound, 'Properties');
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
