/** Real catalogue scopes compose with independent removable column predicates. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
export function registerManufacturerLibraryFilters({ page, until, root }) {
  test('manufacturer library tree descendants and removable compound filters share list and thumbnail results', async () => {
    const p = await page();
    const library = p.getByRole('main', { name: 'Manufacturer parts library', exact: true });
    const button = (name) => library.getByRole('button', { name, exact: true });
    const field = (name) => library.getByLabel(name, { exact: true });
    const tree = library.getByRole('tree', { name: 'Manufacturer part categories', exact: true });
    const node = (name) => tree.getByRole('treeitem', { name, exact: true });
    const table = library.getByRole('table', { name: 'Manufacturer parts', exact: true });
    const count = () => table.locator('tbody tr').count();
    const filter = async (column, value) => {
      await table.getByRole('button', { name: column, exact: true }).click();
      await table.getByRole('searchbox', { name: 'Filter ' + column, exact: true }).fill(value);
    };
    try {
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p
        .getByRole('tabpanel', { name: 'Library', exact: true })
        .getByRole('button', { name: 'Manufacturer parts library', exact: true })
        .click();
      const fixtures = [
        ['North', 'Control', 'Relay', '2'],
        ['North', 'Power', 'Drive', '4'],
        ['North', 'Control', 'Relay', '4'],
        ['South', 'Control', 'Relay', '2'],
      ];
      for (const [i, [manufacturer, series, model, connections]] of fixtures.entries()) {
        await button('New manufacturer part').click();
        await field('Manufacturer').fill('Facet ' + manufacturer);
        await field('Series').fill(series);
        await field('Model').fill(model);
        await field('Order code').fill('COMPOUND-' + i);
        await field('Number of connections').fill(connections);
        await button('Publish part revision').click();
        await until(async () => await button('Edit manufacturer part').isEnabled());
      }
      await field('Search manufacturer parts').fill('COMPOUND-');
      await button('List view').click();
      assert.equal(await count(), 4);
      assert.equal(await field('Filter manufacturer series').count(), 0);
      await node('Devices').click();
      await node('Facet North').click();
      const north = node('Facet North').locator('..');
      assert.equal(await count(), 3);
      await north.getByRole('treeitem', { name: 'Control', exact: true }).click();
      assert.equal(await count(), 2);
      await north.getByRole('treeitem', { name: 'Relay', exact: true }).click();
      assert.equal(await count(), 2);
      await node('COMPOUND-0').click();
      assert.equal(await count(), 1);
      await node('COMPOUND-0').focus();
      await p.keyboard.press('Home');
      await p.keyboard.press('Enter');
      assert.equal(await count(), 4);
      await filter('Manufacturer', 'Facet North');
      assert.equal(await count(), 3);
      await filter('Series', 'Control');
      assert.equal(await count(), 2);
      await filter('Connections', '2');
      assert.equal(await count(), 1);
      const chips = library.getByRole('group', { name: 'Column filters', exact: true });
      assert.equal(await chips.getByRole('button').count(), 3);
      await p.screenshot({ path: resolve(root, 'target/ui/manufacturer-compound-filters.png') });
      const connectionFilter = table.getByRole('searchbox', {
        name: 'Filter Connections',
        exact: true,
      });
      await connectionFilter.evaluate((input) =>
        input.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true })),
      );
      assert.equal(await button('Remove Manufacturer filter').isDisabled(), true);
      await connectionFilter.evaluate((input) =>
        input.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true })),
      );
      await button('Clear Connections filter').click();
      assert.equal(await count(), 2);
      await button('Thumbnail view').click();
      const previews = library.getByRole('group', {
        name: 'Manufacturer part previews',
        exact: true,
      });
      assert.equal(await previews.getByRole('button').count(), 2);
      await button('Remove Series filter').click();
      assert.equal(await previews.getByRole('button').count(), 3);
      await button('List view').click();
      assert.equal(
        await table
          .getByRole('searchbox', { name: 'Filter Manufacturer', exact: true })
          .inputValue(),
        'Facet North',
      );
      await north.getByRole('treeitem', { name: 'Control', exact: true }).click();
      assert.equal(await count(), 2);
      await button('Remove Manufacturer filter').click();
      assert.equal(await count(), 2);
      await node('All parts').click();
      assert.equal(await count(), 4);
      assert.equal(await chips.isVisible(), false);
      await p.screenshot({ path: resolve(root, 'target/ui/manufacturer-tree-filters.png') });
      await button('Edit manufacturer part').click();
      assert.equal(await tree.getAttribute('aria-disabled'), 'true');
      await button('Revert part fields').click();
      await until(async () => await button('Edit manufacturer part').isEnabled());
      await button('Close manufacturer parts library').click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
