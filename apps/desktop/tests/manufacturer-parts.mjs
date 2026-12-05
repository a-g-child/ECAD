/** Generic entry points offer placed symbols and leave declaration authoring in the library. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
export function registerManufacturerParts({ page, until }) {
  test('Manufacturer mapping presents only symbol, part and reference correspondence', async () => {
    const p = await page();
    try {
      const menu = p
        .locator('.menubar .menu')
        .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
      await until(
        async () =>
          await menu.locator('[data-action="project.manufacturer_parts.edit"]').isEnabled(),
      );
      await menu.locator('summary').click();
      await menu.getByRole('button', { name: 'Manufacturer part mapping…', exact: true }).click();
      const dialog = p.getByRole('dialog', { name: 'Manufacturer part mapping', exact: true });
      await dialog.waitFor();
      assert.equal(await dialog.getByRole('checkbox').count(), 0);
      assert.equal(await dialog.locator('details,textarea').count(), 0);
      assert.equal(await dialog.getByLabel('Target symbol').count(), 1);
      assert.equal(await dialog.getByLabel('Manufacturer part', { exact: true }).count(), 1);
      await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
