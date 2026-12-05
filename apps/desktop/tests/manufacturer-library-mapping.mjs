import { choosePlacementSymbol } from './symbol-fixture.mjs';
import { readFile } from 'node:fs/promises';
/** Existing sheet symbols explicitly select captured catalogue parts without changing their representations. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
export function registerManufacturerLibraryMapping({
  page,
  until,
  project,
  replaceProject,
  baseline,
  root,
}) {
  test('sheet symbol explicitly assigns a captured manufacturer catalogue part and retains its symbol and routes', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    const library = p.getByRole('main', { name: 'Manufacturer parts library', exact: true });
    const field = (name) => library.getByLabel(name, { exact: true });
    const button = (name) => library.getByRole('button', { name, exact: true });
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
          ).ok,
      );
    try {
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
      await choosePlacementSymbol(p);
      const placement = p.getByRole('dialog', { name: 'Place symbol', exact: true });
      await placement.getByLabel('Designation', { exact: true }).fill('-MFP-MAPPING');
      await placement.getByLabel('Origin X', { exact: true }).fill('20 mm');
      await placement.getByLabel('Origin Y', { exact: true }).fill('50 mm');
      await placement.getByRole('button', { name: 'Place device', exact: true }).click();
      await placement.waitFor({ state: 'hidden' });
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p
        .getByRole('tabpanel', { name: 'Library', exact: true })
        .getByRole('button', { name: 'Manufacturer parts library', exact: true })
        .click();
      await button('New manufacturer part').click();
      await field('Manufacturer').fill('Sheet mapping maker');
      await field('Order code').fill('SHEET-MAPPING');
      await field('Series').fill('Mapping library series');
      await field('Model').fill('Mapping library model');
      await field('Number of connections').fill('2');
      await field('Connection 1 details').fill('24V reference');

      await button('Publish part revision').click();
      await until(async () => await button('New part revision').isEnabled());
      await button('Close manufacturer parts library').click();
      const before = (await snapshot()).snapshot;
      const symbol = before.scene.find(
        (r) => r.target.kind === 'symbol' && r.label === '-MFP-MAPPING',
      );
      assert.ok(symbol);
      await p
        .locator(`.canvas [data-object="symbol:${symbol.target.id}"] .symbol-bounds`)
        .click({ button: 'right' });
      const menu = p.getByRole('dialog', { name: 'Symbol menu', exact: true });
      await menu.getByRole('button', { name: 'Manufacturer part mapping…', exact: true }).click();
      const review = p.getByRole('dialog', { name: 'Manufacturer part mapping', exact: true });
      await review.waitFor();
      const row = (await snapshot()).manufacturer_parts;
      assert.equal(
        await review.getByLabel('Target symbol', { exact: true }).inputValue(),
        row.selected_device,
      );
      const part = row.parts.find((p) => p.order_code === 'SHEET-MAPPING');
      assert.ok(part);
      assert.ok(row.catalogue_parts.includes(part.key));
      const chooser = p.getByRole('dialog', { name: 'Choose manufacturer part', exact: true });
      const browse = review.getByRole('button', { name: 'Browse MFP library…', exact: true });
      await browse.click();
      await chooser.waitFor();
      await chooser
        .getByLabel('Search manufacturer parts', { exact: true })
        .fill('Mapping library model');
      assert.ok(
        await chooser
          .getByRole('treeitem', { name: 'Mapping library series', exact: true })
          .count(),
      );
      await chooser
        .getByRole('button', { name: 'Sheet mapping maker SHEET-MAPPING', exact: true })
        .click();
      await chooser.getByRole('button', { name: 'Cancel', exact: true }).click();
      await chooser.waitFor({ state: 'hidden' });
      assert.equal(await review.getByLabel('Manufacturer part', { exact: true }).inputValue(), '');
      await browse.click();
      await chooser
        .getByLabel('Search manufacturer parts', { exact: true })
        .fill('Mapping library model');
      await chooser.getByRole('button', { name: 'Thumbnail view', exact: true }).click();
      await chooser
        .getByRole('button', { name: 'Sheet mapping maker SHEET-MAPPING', exact: true })
        .click();
      await p.screenshot({ path: `${root}/target/ui/mfp-library-picker.png` });
      await chooser.getByLabel('Search manufacturer parts', { exact: true }).press('Control+Enter');
      await chooser.waitFor({ state: 'hidden' });
      assert.equal(await review.isVisible(), true);
      assert.equal(
        await review.getByLabel('Manufacturer part', { exact: true }).inputValue(),
        part.key,
      );
      assert.equal(
        await review.getByLabel('Target symbol', { exact: true }).inputValue(),
        row.selected_device,
      );
      assert.equal(await review.getByLabel('Target symbol').isVisible(), false);
      assert.equal(await review.getByRole('checkbox').count(), 0);
      assert.equal(await review.locator('details').count(), 0);
      assert.equal(await review.getByLabel('Mapping mode').inputValue(), 'automatic');
      assert.equal(await review.locator('.part-mapping-graph').isVisible(), false);
      await until(
        async () =>
          await review.getByRole('button', { name: 'Apply part mapping', exact: true }).isEnabled(),
      );
      await p.screenshot({ path: `${root}/target/ui/device-part-automatic.png` });
      await review.getByLabel('Mapping mode').selectOption('custom');
      const actual = row.devices.find((d) => d.id === row.selected_device);
      assert.equal(actual.terminals.length, 2);
      assert.match(actual.label, /MFP-MAPPING/);
      const graph = review.locator('.part-mapping-graph');
      const terminal = (i) => graph.getByRole('button', { name: `Symbol pin ${i}`, exact: true });
      const contact = (i) =>
        graph.getByRole('button', { name: `Part connection ${i}`, exact: true });
      await terminal(1).focus();
      await terminal(1).press('Enter');
      await contact(2).focus();
      await contact(2).press('Space');
      await terminal(2).click();
      await contact(1).click();
      await until(
        async () =>
          await review.getByRole('button', { name: 'Apply part mapping', exact: true }).isEnabled(),
      );
      await review.getByLabel('Mapping mode').selectOption('automatic');
      await review.getByLabel('Mapping mode').selectOption('custom');
      await until(async () => (await graph.locator('.part-mapping-links path').count()) === 2);
      // Composition blocks commit; the retained reference draft survives a reload.
      await review
        .getByLabel('Mapping mode')
        .evaluate((input) =>
          input.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true })),
        );
      assert.equal(
        await review.getByRole('button', { name: 'Apply part mapping', exact: true }).isDisabled(),
        true,
      );
      await p.keyboard.press('Control+Enter');
      assert.equal(await review.isVisible(), true);
      await review
        .getByLabel('Mapping mode')
        .evaluate((input) =>
          input.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true })),
        );
      await until(async () => (await snapshot()).manufacturer_parts?.draft?.mode === 'custom');
      await p.reload();
      await review.waitFor();
      assert.equal(await review.getByLabel('Mapping mode').inputValue(), 'custom');
      await p.emulateMedia({ colorScheme: 'dark' });
      await p.waitForFunction(() => document.documentElement.dataset.theme === 'dark');
      await p.evaluate(
        () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))),
      );
      await p.screenshot({ path: `${root}/target/ui/device-part-mapping.png` });
      await p.setViewportSize({ width: 960, height: 640 });
      const frame = await review.boundingBox();
      assert.ok(
        frame.x >= 0 &&
          frame.y >= 0 &&
          frame.x + frame.width <= 960 &&
          frame.y + frame.height <= 640,
      );
      assert.equal(await graph.evaluate((node) => node.scrollWidth <= node.clientWidth + 1), true);
      await p.screenshot({ path: `${root}/target/ui/device-part-mapping-narrow.png` });
      await p.setViewportSize({ width: 1360, height: 880 });
      await until(
        async () =>
          await review.getByRole('button', { name: 'Apply part mapping', exact: true }).isEnabled(),
      );
      await review.getByRole('button', { name: 'Apply part mapping', exact: true }).click();
      await review.waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot()).snapshot.scene, before.scene);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(
        async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
      );
      assert.deepEqual((await snapshot()).snapshot.scene, before.scene);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
