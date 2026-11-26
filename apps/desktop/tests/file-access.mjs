/** Project access remains explicit and registry-backed after removing the duplicate File ribbon. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { menuCommand } from './command-surface.mjs';
export function registerFileAccess({ page, until }) {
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
  test('File consolidation retains registered project access, pending fields and visible search without a duplicate tab', async () => {
    const p = await page();
    assert.equal(await p.getByRole('tab', { name: 'File', exact: true }).count(), 0);
    assert.equal(await p.locator('.ribbon [data-planned]').count(), 0);
    assert.equal(await p.locator('.ribbon-hint').count(), 0);
    for (const id of [
      'document.new',
      'document.open',
      'document.save',
      'document.metadata.edit',
      'workspace.profiles',
      'project.cables.edit',
      'drawing.styles.edit',
      'drawing.sheets.edit',
      'reports.connections',
      'workspace.palette',
    ])
      assert.ok(await p.locator(`[data-action="${id}"]`).count(), id);
    await p.locator('.tree-item[data-object="label:00000000000000000000000000000001"]').click();
    const font = p.getByRole('textbox', { name: 'Font family', exact: true });
    const original = await font.inputValue();
    await font.fill('Pending project access field');
    await until(async () => !!(await snapshot(p)).inspector_pending);
    const before = await snapshot(p),
      bounds = await p.locator('.editor-center').boundingBox();
    const menu = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: /^File$/ }) });
    await menu.locator('summary').click();
    assert.equal(await font.inputValue(), 'Pending project access field');
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    await menu.locator('summary').click();
    await p.locator('.header-search').click();
    const search = p.getByRole('textbox', { name: 'Search commands', exact: true });
    await search.fill('document.new');
    assert.equal(
      await p.locator('[data-command="document.new"] .palette-location').innerText(),
      'File menu',
    );
    await search.press('Escape');
    assert.deepEqual((await snapshot(p)).inspector_pending, before.inspector_pending);
    assert.deepEqual(await p.locator('.editor-center').boundingBox(), bounds);
    await font.press('Escape');
    await until(async () => !(await snapshot(p)).inspector_pending);
    assert.equal(await font.inputValue(), original);
    await menuCommand(p, 'File', 'document.new');
    const dialog = p.getByRole('dialog', { name: 'New project', exact: true });
    await dialog.waitFor();
    await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    await p.setViewportSize({ width: 960, height: 640 });
    assert.equal(
      await p.locator('.ribbon-tabs').evaluate((n) => n.scrollWidth > n.clientWidth),
      false,
    );
    assert.equal(await p.locator('.header-search').isVisible(), true);
    assert.equal((await p.locator('.header-search kbd').innerText()) !== '', true);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
