/** Manual wire numbers use captured property edits and explicitly selected CSV formats. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerWireNumbers({ page, until, project, replaceProject, baseline }) {
  test('Manual wire numbers preserve leading zeroes, reject duplicates, undo, reopen and export explicitly', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    try {
      const key = (n) => `conductor:${n.toString(16).padStart(32, '0')}`;
      const select = async (n) => {
        await p.locator(`.tree button[data-object="${key(n)}"]`).click();
        await until(
          async () =>
            (await p.locator('[data-inspected-object]').getAttribute('data-inspected-object')) ===
            key(n),
        );
      };
      const number = () => p.getByRole('textbox', { name: 'Wire number', exact: true });
      await select(1);
      await number().fill('W001');
      await number().press('Enter');
      await until(async () =>
        (await p.locator('.status-message').innerText()).includes('one undo'),
      );
      assert.equal(await number().inputValue(), 'W001');
      await select(2);
      await number().fill('W001');
      await number().press('Enter');
      await until(async () =>
        (await p.locator('.status-message').innerText()).includes('already assigned'),
      );
      assert.equal(await number().inputValue(), 'W001');
      await number().press('Escape');
      await until(async () => (await number().inputValue()) === '');
      await select(1);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await number().inputValue()) === '');
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(async () => (await number().inputValue()) === 'W001');
      await p.getByRole('button', { name: 'Save project', exact: true }).click();
      await until(
        async () =>
          JSON.parse(await readFile(project(), 'utf8')).wire_numbers?.[0]?.number === 'W001',
      );
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(saved.schema_version, 21);
      await p.close();
      await replaceProject(saved);
      const reopened = await page();
      try {
        await reopened.locator(`.tree button[data-object="${key(1)}"]`).click();
        assert.equal(
          await reopened.getByRole('textbox', { name: 'Wire number', exact: true }).inputValue(),
          'W001',
        );
        const menu = reopened
          .locator('.menubar .menu')
          .filter({ has: reopened.locator('summary', { hasText: /^Reports$/ }) });
        for (const extended of [true, false]) {
          await menu.locator('summary').click();
          await menu.getByRole('button', { name: 'Export CSV', exact: true }).click();
          await menu.getByRole('button', { name: 'Wire list', exact: true }).click();
          const download = reopened.waitForEvent('download');
          await menu
            .getByRole('button', {
              name: extended ? 'Export wire list CSV with wire numbers' : 'Export wire list CSV',
              exact: true,
            })
            .click();
          const result = await download;
          const csv = await readFile(await result.path(), 'utf8');
          assert.equal(
            result.suggestedFilename(),
            extended ? 'wire-list-with-numbers.csv' : 'wire-list.csv',
          );
          assert.equal(csv.includes('"wire_number"'), extended);
          assert.equal(csv.includes('"W001"'), extended);
        }
        assert.deepEqual(reopened.errors, []);
      } finally {
        await reopened.close();
      }
      assert.deepEqual(p.errors, []);
    } finally {
      if (!p.isClosed()) await p.close();
      await replaceProject(original);
    }
  });
}
