/** Named engineering groups dispatch existing Rust workflows and preserve workspace preferences. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { clickCommand } from './command-surface.mjs';

export function registerEngineeringRibbons({ page, until, root }) {
  const tab = (p, name) => p.getByRole('tab', { name, exact: true });
  const menu = (p, name) => p.getByRole('dialog', { name: `${name} commands`, exact: true });
  const group = (p, key) => p.locator(`[data-ribbon-group="${key}"]`);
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
  const open = async (p, key, name) => {
    await group(p, key)
      .getByRole('button', { name: `${name} commands`, exact: true })
      .click();
    await menu(p, name).waitFor();
    return menu(p, name);
  };
  test('engineering ribbon pins are independent, retain pending fields, persist and fit at 960 pixels', async () => {
    const p = await page();
    await p.locator('.tree-item[data-object="label:00000000000000000000000000000001"]').click();
    const font = p.getByRole('textbox', { name: 'Font family', exact: true });
    await font.fill('Uncommitted engineering ribbon field');
    const before = await snapshot(p);
    await p.setViewportSize({ width: 960, height: 640 });
    const bounds = await p.locator('.editor-center').boundingBox();
    for (const name of ['Electrical', 'Review']) {
      await tab(p, name).click();
      const panel = p.getByRole('tabpanel', { name, exact: true });
      assert.equal(await panel.evaluate((node) => node.scrollWidth > node.clientWidth), false);
      assert.deepEqual(
        await panel
          .locator('.ribbon-commands .ribbon-caption')
          .evaluateAll((nodes) =>
            nodes
              .filter((node) => node.scrollWidth > node.clientWidth)
              .map((node) => node.textContent),
          ),
        [],
      );
      assert.deepEqual(await p.locator('.editor-center').boundingBox(), bounds);
    }
    let popup = await open(p, 'review.exports', 'Export CSV');
    await popup.getByRole('button', { name: 'Pin Cable structure', exact: true }).click();
    await popup.getByRole('button', { name: 'Move Cable structure earlier', exact: true }).click();
    await p.keyboard.press('Escape');
    await tab(p, 'Electrical').click();
    popup = await open(p, 'electrical.wiring', 'Wiring');
    await popup.getByRole('button', { name: 'Pin Number', exact: true }).click();
    await popup.getByRole('button', { name: 'Move Number earlier', exact: true }).click();
    await p.keyboard.press('Escape');
    assert.deepEqual(
      await group(p, 'electrical.wiring')
        .locator('.ribbon-commands > button')
        .evaluateAll((nodes) => nodes.map((n) => n.dataset.action)),
      ['drawing.conductor.create', 'project.wires.number'],
    );
    assert.equal(await font.inputValue(), 'Uncommitted engineering ribbon field');
    const after = await snapshot(p);
    assert.deepEqual(after.revision, before.revision);
    assert.deepEqual(after.scene, before.scene);
    assert.deepEqual(after.inspector_pending, before.inspector_pending);
    await p.screenshot({ path: resolve(root, 'target/ui/ribbon-electrical.png') });
    await font.press('Escape');
    await until(async () => !(await snapshot(p)).inspector_pending);
    await p.reload();
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
    await tab(p, 'Electrical').click();
    assert.equal(
      await group(p, 'electrical.wiring')
        .locator('.ribbon-commands [data-action="project.wires.number"]')
        .count(),
      1,
    );
    popup = await open(p, 'electrical.wiring', 'Wiring');
    await popup.getByRole('button', { name: 'Reset Wiring pins', exact: true }).click();
    await p.keyboard.press('Escape');
    const saved = await p.evaluate(() => JSON.parse(localStorage.getItem('ecad.ribbon-pins.v1')));
    assert.deepEqual(saved.groups['review.exports'], [
      'reports.wires.export',
      'reports.cable_structure.export',
      'reports.devices.export',
    ]);
    assert.equal(saved.groups['electrical.wiring'], undefined);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('engineering ribbon commands open existing captured electrical reviews without committing', async () => {
    const p = await page();
    const before = await snapshot(p);
    await tab(p, 'Electrical').click();
    for (const [action, name] of [
      ['project.manufacturer_parts.edit', 'Manufacturer part mapping'],
      ['project.cable_parts.edit', 'Cable part mapping'],
      ['project.terminal_bridges.edit', 'Terminal bridges'],
      ['project.junctions.create', 'Create junction or splice'],
      ['project.cables.edit', 'Cables and cores'],
      ['project.hierarchy.edit', 'Hierarchy overview and detail'],
    ]) {
      await p
        .locator('#ribbon-panel-electrical .ribbon-commands')
        .locator(`[data-action="${action}"]`)
        .click();
      const dialog = p.getByRole('dialog', { name, exact: true });
      await dialog.waitFor();
      await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      await until(
        async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
      );
    }
    const popup = await open(p, 'electrical.devices', 'Devices');
    await popup.locator('[data-action="project.connection_labels.edit"]').click();
    const labels = p.getByRole('dialog', { name: 'Connection labels and profiles', exact: true });
    await labels.waitFor();
    await labels.getByRole('button', { name: 'Cancel', exact: true }).click();
    await labels.waitFor({ state: 'hidden' });
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    await tab(p, 'Review').click();
    await group(p, 'review.inspect').locator('[data-action="reports.diagnostics"]').click();
    await p.locator('.report-pane').waitFor();
    assert.match(await p.locator('.report-pane .pane-header').innerText(), /diagnostics/i);
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    await p.screenshot({ path: resolve(root, 'target/ui/ribbon-review.png') });
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('engineering ribbon choice survives a template editor round trip and exposes unavailable updates', async () => {
    const p = await page();
    await tab(p, 'Review').click();
    const popup = await open(p, 'review.updates', 'Revision updates');
    const symbol = popup.locator('[data-action="drawing.symbol.update"]');
    assert.equal(await symbol.isDisabled(), true);
    assert.ok(await symbol.getAttribute('aria-description'));
    assert.match(await symbol.getAttribute('title'), /.+/);
    assert.equal(
      await popup.getByRole('button', { name: 'Unpin Symbols', exact: true }).isEnabled(),
      true,
    );
    await p.keyboard.press('Escape');
    const view = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: /^View$/ }) });
    await view.locator('summary').click();
    await view.getByRole('button', { name: 'Command palette', exact: true }).click();
    await p
      .getByRole('textbox', { name: 'Search commands', exact: true })
      .fill('Drawing templates');
    await p.locator('.palette-results button').filter({ hasText: 'Drawing templates' }).click();
    const template = p.getByRole('tabpanel', { name: 'Template', exact: true });
    await template.waitFor();
    await clickCommand(p, 'Close template editor', template);
    await p.getByRole('region', { name: 'Drawing sheet editor', exact: true }).waitFor();
    assert.equal(await tab(p, 'Review').getAttribute('aria-selected'), 'true');
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
