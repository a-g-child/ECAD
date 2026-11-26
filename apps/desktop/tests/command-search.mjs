/** Rich discovery still uses original captured targets, registry metadata and ordinary Rust history. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { clickCommand } from './command-surface.mjs';
import { openSymbolEditor } from './symbol-fixture.mjs';
export function registerCommandSearch({ page, until, root }) {
  const search = (p) => p.getByRole('textbox', { name: 'Search commands', exact: true });
  const results = (p) => p.locator('.palette-results');
  const row = (p, id) => results(p).locator(`[data-command="${id}"]`);
  const open = async (p) => {
    await p.locator('[data-focus="canvas"]:visible').first().focus();
    await p.keyboard.press('ControlOrMeta+Shift+p');
    await search(p).waitFor();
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
  test('command discovery searches real registry keywords, descriptions and locations with clear empty results', async () => {
    const p = await page();
    const before = await snapshot(p);
    await open(p);
    await search(p).fill(' ＢＯＭ ');
    assert.deepEqual(
      await results(p)
        .locator('button')
        .evaluateAll((nodes) => nodes.map((n) => n.dataset.command).sort()),
      [
        'project.cable_parts.edit',
        'project.manufacturer_parts.edit',
        'reports.bom.cables',
        'reports.bom.devices',
        'reports.bom.export_cables',
        'reports.bom.export_cores',
        'reports.bom.export_devices',
      ],
    );
    for (const id of ['project.cable_parts.edit', 'project.manufacturer_parts.edit'])
      assert.equal(await row(p, id).locator('.palette-location').innerText(), 'Electrical → Parts');
    await search(p).fill('immutable terminal mappings');
    assert.equal(await row(p, 'project.manufacturer_parts.edit').count(), 1);
    assert.match(
      await row(p, 'project.manufacturer_parts.edit').locator('.palette-description').innerText(),
      /explicit terminal mappings/,
    );
    await search(p).fill('Parts mapping');
    assert.deepEqual(
      await results(p)
        .locator('button')
        .evaluateAll((nodes) => nodes.map((n) => n.dataset.command).sort()),
      ['project.cable_parts.edit', 'project.manufacturer_parts.edit', 'reports.bom.export_cores'],
    );
    await p.setViewportSize({ width: 960, height: 640 });
    assert.equal(await p.locator('.palette').evaluate((n) => n.scrollWidth > n.clientWidth), false);
    await p.screenshot({ path: resolve(root, 'target/ui/command-discovery.png') });
    await search(p).fill('nothing_matches_this_command_7391');
    assert.equal(await results(p).locator('button').count(), 0);
    assert.match(await results(p).innerText(), /No commands match/);
    await search(p).press('Enter');
    assert.equal(await p.locator('.palette').isVisible(), true);
    await search(p).press('Escape');
    assert.equal(await p.locator('.palette').isVisible(), false);
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('command discovery keyboard and IME protections retain captured Move targets and exact undo', async () => {
    const p = await page();
    const target = 'label:00000000000000000000000000000001';
    await p.locator(`.tree-item[data-object="${target}"]`).click();
    const before = await snapshot(p);
    await open(p);
    await search(p).fill('drawing.selection.move');
    assert.equal(
      await results(p).locator('button').first().getAttribute('data-command'),
      'drawing.selection.move',
    );
    assert.match(await row(p, 'drawing.selection.move').locator('kbd').innerText(), /M/);
    await search(p).dispatchEvent('compositionstart');
    const prevented = await search(p).evaluate((node) => {
      const event = new KeyboardEvent('keydown', {
        key: 'Enter',
        isComposing: true,
        bubbles: true,
        cancelable: true,
      });
      node.dispatchEvent(event);
      return event.defaultPrevented;
    });
    assert.equal(prevented, false);
    assert.equal(await p.locator('.palette').isVisible(), true);
    await search(p).dispatchEvent('compositionend');
    await search(p).dispatchEvent('keydown', { key: 'Enter', repeat: true, bubbles: true });
    assert.equal(await p.locator('.palette').isVisible(), true);
    await search(p).press('ArrowDown');
    assert.equal(
      await row(p, 'drawing.selection.move').evaluate((node) => node === document.activeElement),
      true,
    );
    await row(p, 'drawing.selection.move').press('ArrowUp');
    assert.equal(await search(p).evaluate((node) => node === document.activeElement), true);
    await search(p).press('Enter');
    const x = p.getByRole('textbox', { name: 'Move X (µm)', exact: true });
    await x.waitFor();
    await x.fill('2000');
    const apply = p.getByRole('button', { name: 'Apply', exact: true });
    await until(async () => await apply.isEnabled());
    await apply.click();
    await until(
      async () => JSON.stringify((await snapshot(p)).scene) !== JSON.stringify(before.scene),
    );
    await p.locator('.quick-access [data-action="document.undo"]').click();
    await until(
      async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(before.scene),
    );
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('command discovery retains unavailable exact matches and finds the owning definition editor location', async () => {
    const p = await page();
    const before = await snapshot(p);
    await open(p);
    await search(p).fill('drawing.selection.distribute');
    const distribute = row(p, 'drawing.selection.distribute');
    assert.equal(await distribute.isDisabled(), true);
    assert.ok(await distribute.locator('.palette-reason').innerText());
    await search(p).press('Enter');
    assert.equal(await p.locator('.palette').isVisible(), true);
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    await search(p).press('Escape');
    await open(p);
    await search(p).fill('symbol.selection.arrange');
    assert.match(
      await row(p, 'symbol.selection.arrange').locator('.palette-reason').innerText(),
      /Open an applicable editor/,
    );
    assert.doesNotMatch(await row(p, 'symbol.selection.arrange').innerText(), /planned/);
    await search(p).press('Escape');
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await clickCommand(p, 'Drawing templates');
    const template = p.getByRole('tabpanel', { name: 'Template', exact: true });
    await template.waitFor();
    await open(p);
    await search(p).fill('drawing.view.fit');
    assert.equal(
      await row(p, 'drawing.view.fit').locator('.palette-location').innerText(),
      'Template → View',
    );
    await search(p).press('Escape');
    await clickCommand(p, 'Close template editor', template);
    await openSymbolEditor(p);
    await open(p);
    await search(p).fill('drawing.view.fit');
    assert.equal(
      await row(p, 'drawing.view.fit').locator('.palette-location').innerText(),
      'Symbol → Draw',
    );
    await search(p).press('Escape');
    await clickCommand(
      p,
      'Discard symbol draft',
      p.getByRole('tabpanel', { name: 'Symbol', exact: true }),
    );
    await p.getByRole('region', { name: 'Drawing sheet editor', exact: true }).waitFor();
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
