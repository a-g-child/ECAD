/** Shared structural maps drive default placement without changing existing occurrences. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { choosePlacementSymbol } from './symbol-fixture.mjs';
export function registerSymbolPartMapping({
  page,
  until,
  project,
  replaceProject,
  baseline,
  root,
}) {
  test('Reusable symbol part mapper supports click and drag links, unused connections and automatic reassignable defaults', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    const library = p.getByRole('main', { name: 'Manufacturer parts library', exact: true });
    const mapper = p.getByRole('region', { name: 'Symbol manufacturer mapping', exact: true });
    const open = async () => {
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p
        .getByRole('tabpanel', { name: 'Library', exact: true })
        .getByRole('button', { name: 'Manufacturer parts library', exact: true })
        .click();
    };
    try {
      await open();
      await library.getByRole('button', { name: 'New manufacturer part', exact: true }).click();
      await library.getByLabel('Manufacturer', { exact: true }).fill('Interactive mapping maker');
      await library.getByLabel('Order code', { exact: true }).fill('MAP-THREE');
      await library.getByLabel('Number of connections', { exact: true }).fill('3');
      await library.getByRole('button', { name: 'Publish part revision', exact: true }).click();
      await until(
        async () =>
          await library.getByRole('button', { name: 'Assign to symbol', exact: true }).isEnabled(),
      );
      await library.getByRole('button', { name: 'Assign to symbol', exact: true }).click();
      await mapper.waitFor();
      await mapper
        .getByLabel('Mapping symbol', { exact: true })
        .selectOption({ label: 'Generic two-pin device · Revision 1' });
      await mapper.getByRole('button', { name: 'Browse MFP library…', exact: true }).click();
      const partChooser = p.getByRole('dialog', { name: 'Choose manufacturer part', exact: true });
      await partChooser.getByLabel('Search manufacturer parts', { exact: true }).fill('MAP-THREE');
      await partChooser
        .getByRole('button', { name: 'Interactive mapping maker MAP-THREE', exact: true })
        .click();
      await partChooser.getByRole('button', { name: 'Select MFP', exact: true }).click();
      await partChooser.waitFor({ state: 'hidden' });
      assert.match(
        await mapper
          .getByLabel('Mapping symbol', { exact: true })
          .locator('option:checked')
          .innerText(),
        /Generic two-pin device/,
      );
      assert.equal(await mapper.getByLabel('Mapping mode').inputValue(), 'automatic');
      assert.equal(await mapper.locator('.part-mapping-graph').isVisible(), false);
      await mapper.getByLabel('Mapping mode').selectOption('custom');
      assert.match(await mapper.innerText(), /2 of 2 reference pins mapped/);
      await mapper.getByRole('button', { name: 'Remove mapping for pin 1', exact: true }).click();
      await mapper.getByRole('button', { name: 'Symbol pin 1', exact: true }).click();
      await mapper.getByRole('button', { name: 'Part connection 3', exact: true }).click();
      await mapper.getByRole('button', { name: 'Remove mapping for pin 2', exact: true }).click();
      const a = await mapper
        .getByRole('button', { name: 'Symbol pin 2', exact: true })
        .boundingBox();
      const b = await mapper
        .getByRole('button', { name: 'Part connection 2', exact: true })
        .boundingBox();
      await p.mouse.move(a.x + a.width / 2, a.y + a.height / 2);
      await p.mouse.down();
      await p.mouse.move(b.x + b.width / 2, b.y + b.height / 2, { steps: 8 });
      await p.mouse.up();
      await until(
        async () =>
          await mapper.getByRole('button', { name: 'Apply part mapping', exact: true }).isEnabled(),
      );
      await p.screenshot({ path: `${root}/target/ui/symbol-part-mapping.png` });
      await mapper.getByRole('button', { name: 'Apply part mapping', exact: true }).click();
      await until(async () => /Mapping saved/.test(await mapper.innerText()));
      await mapper
        .getByRole('button', { name: 'Close symbol manufacturer mapping', exact: true })
        .click();
      await library
        .getByRole('button', { name: 'Close manufacturer parts library', exact: true })
        .click();
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
      await choosePlacementSymbol(p);
      const placement = p.getByRole('dialog', { name: 'Place symbol', exact: true });
      await until(async () =>
        /Default part: Interactive mapping maker MAP-THREE/.test(await placement.innerText()),
      );
      assert.equal(
        await placement.getByLabel('Terminal for pin 1', { exact: true }).inputValue(),
        '3',
      );
      await placement.getByLabel('Designation', { exact: true }).fill('-AUTO-MAPPED');
      await placement.getByRole('button', { name: 'Place device', exact: true }).click();
      await placement.waitFor({ state: 'hidden' });
      // Default choice can be changed afterward through the existing occurrence review.
      const state = await p.evaluate(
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
      const symbol = state.scene.find(
        (s) => s.target.kind === 'symbol' && s.label === '-AUTO-MAPPED',
      );
      assert.ok(symbol);
      await p
        .locator(`.canvas [data-object="symbol:${symbol.target.id}"] .symbol-bounds`)
        .click({ button: 'right' });
      await p
        .getByRole('dialog', { name: 'Symbol menu', exact: true })
        .getByRole('button', { name: 'Manufacturer part mapping…', exact: true })
        .click();
      const review = p.getByRole('dialog', { name: 'Manufacturer part mapping', exact: true });
      await review.waitFor();
      assert.match(await review.innerText(), /MAP-THREE/);
      assert.equal(await review.getByLabel('Target symbol').isVisible(), false);
      assert.equal(await review.getByLabel('Mapping mode').inputValue(), 'custom');
      assert.equal(await review.getByRole('button', { name: /^Symbol pin / }).count(), 2);
      assert.equal(await review.getByRole('button', { name: /^Part connection / }).count(), 3);
      assert.equal(await review.getByRole('checkbox').count(), 0);
      await review.getByRole('button', { name: 'Cancel', exact: true }).click();
      await open();
      await library.getByLabel('Search manufacturer parts', { exact: true }).fill('MAP-THREE');
      await library
        .getByRole('button', { name: 'Interactive mapping maker MAP-THREE', exact: true })
        .click();
      await library.getByRole('button', { name: 'Assign to symbol', exact: true }).click();
      await mapper.waitFor();
      assert.equal(await mapper.getByLabel('Mapping mode').inputValue(), 'custom');
      await mapper.getByLabel('Mapping mode').selectOption('automatic');
      await mapper.getByLabel('Mapping mode').selectOption('custom');
      assert.equal(await mapper.locator('.part-mapping-links path').count(), 2);
      await mapper.getByRole('button', { name: 'Cancel', exact: true }).click();
      await library
        .getByRole('button', { name: 'Close manufacturer parts library', exact: true })
        .click();
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p.getByRole('button', { name: 'Symbol library', exact: true }).click();
      const symbols = p.getByRole('dialog', { name: 'Symbol library', exact: true });
      await symbols.waitFor();
      await symbols.getByLabel('Search symbol library', { exact: true }).fill('MAP-THREE');
      const generic = symbols
        .locator('.symbol-library-tree summary')
        .filter({ hasText: /^Generic two-pin device$/ })
        .first();
      await generic.click();
      const defaultPart = symbols.getByLabel('Default manufacturer part', { exact: true });
      await until(async () => !!(await defaultPart.inputValue()));
      const savedDefault = await defaultPart.inputValue();
      await defaultPart.selectOption('');
      await until(async () => await defaultPart.isEnabled());
      assert.equal(await defaultPart.inputValue(), '');
      await symbols.getByRole('button', { name: 'Close library', exact: true }).click();
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
      await choosePlacementSymbol(p);
      await placement.getByLabel('Designation', { exact: true }).fill('-REUSE-CUSTOM');
      await placement.getByLabel('Origin X', { exact: true }).fill('80 mm');
      await placement.getByRole('button', { name: 'Place device', exact: true }).click();
      await placement.waitFor({ state: 'hidden' });
      const current = await p.evaluate(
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
      const genericOccurrence = current.scene.find(
        (s) => s.target.kind === 'symbol' && s.label === '-REUSE-CUSTOM',
      );
      await p
        .locator(`.canvas [data-object="symbol:${genericOccurrence.target.id}"] .symbol-bounds`)
        .click({ button: 'right' });
      await p
        .getByRole('dialog', { name: 'Symbol menu', exact: true })
        .getByRole('button', { name: 'Manufacturer part mapping…', exact: true })
        .click();
      await review.waitFor();
      await review.getByLabel('Manufacturer part', { exact: true }).selectOption(savedDefault);
      assert.equal(await review.getByLabel('Mapping mode').inputValue(), 'custom');
      await until(
        async () =>
          await review.getByRole('button', { name: 'Apply part mapping', exact: true }).isEnabled(),
      );
      await review.getByRole('button', { name: 'Cancel', exact: true }).click();
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p.getByRole('button', { name: 'Symbol library', exact: true }).click();
      await symbols.waitFor();
      await symbols.getByLabel('Search symbol library', { exact: true }).fill('MAP-THREE');
      await generic.click();
      await defaultPart.selectOption(savedDefault);
      await until(async () => await defaultPart.isEnabled());
      await symbols
        .getByRole('treeitem', {
          name: 'Interactive mapping maker MAP-THREE · Default',
          exact: true,
        })
        .first()
        .click();
      await mapper.waitFor();
      assert.equal(await mapper.getByLabel('Mapping symbol', { exact: true }).isVisible(), false);
      assert.equal(await mapper.getByLabel('Mapping mode').inputValue(), 'custom');
      await p.screenshot({ path: `${root}/target/ui/symbol-assigned-part.png` });
      await mapper.getByRole('button', { name: 'Cancel', exact: true }).click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
