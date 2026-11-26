/** Canvas/explorer navigation retains exact targets and leaves project history unchanged. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
export function registerLinkedNavigation({ page, until }) {
  const ready = (p) =>
    until(
      async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
    );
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
  test('canvas menu finds an exact object in closed explorer branches and locates it without document edits', async () => {
    const p = await page({ electrical: false });
    try {
      await p.setViewportSize({ width: 960, height: 640 });
      await p.locator('.canvas').focus();
      await p.keyboard.press('f');
      await ready(p);
      const object = p.locator('svg.drawing [data-object^="label:"]').first();
      const key = await object.getAttribute('data-object');
      const before = await snapshot(p);
      const camera = await p.locator('svg.drawing').getAttribute('viewBox');
      await object.locator('.ink').first().click({ button: 'right' });
      const menu = p.getByRole('dialog', { name: 'Drawing object actions', exact: true });
      await menu.waitFor();
      const find = menu.getByRole('button', { name: 'Find in explorer', exact: true });
      await until(async () => await find.isEnabled());
      await find.click();
      await menu.waitFor({ state: 'hidden' });
      const row = p.locator(`.tree button[data-object="${key}"]`);
      await until(async () => await row.evaluate((n) => n === document.activeElement));
      assert.equal(await p.locator('.tree').getAttribute('data-mode'), 'electrical');
      assert.equal(await row.isVisible(), true);
      assert.equal(await p.locator('svg.drawing').getAttribute('viewBox'), camera);
      await row.press('Shift+F10');
      const explorerMenu = p.getByRole('dialog', {
        name: 'Electrical object actions',
        exact: true,
      });
      await explorerMenu.waitFor();
      const locate = explorerMenu.getByRole('button', { name: 'Locate on drawing', exact: true });
      await until(async () => await locate.isEnabled());
      await locate.click();
      await explorerMenu.waitFor({ state: 'hidden' });
      await until(
        async () => await p.locator('.canvas').evaluate((n) => n === document.activeElement),
      );
      assert.equal(await p.locator(`svg.drawing [data-object="${key}"].selected`).count(), 1);
      const after = await snapshot(p);
      for (const field of ['revision', 'scene', 'dirty'])
        assert.deepEqual(after[field], before[field]);
      await p.keyboard.press('Shift+F10');
      await menu.waitFor();
      await p.keyboard.press('Escape');
      await menu.waitFor({ state: 'hidden' });
      await until(
        async () => await p.locator('.canvas').evaluate((n) => n === document.activeElement),
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('physical explorer objects choose an exact drawing appearance without document edits', async () => {
    const p = await page();
    try {
      const source = p.locator('.tree button[data-object^="device:"]').first();
      const sourceKey = await source.getAttribute('data-object');
      await source.click({ button: 'right' });
      const menu = p.getByRole('dialog', { name: 'Electrical object actions', exact: true });
      const locate = menu.getByRole('button', { name: 'Locate on drawing', exact: true });
      await until(async () => await locate.isEnabled());
      const before = await snapshot(p);
      const camera = await p.locator('svg.drawing').getAttribute('viewBox');
      await locate.click();
      const chooser = p.getByRole('dialog', { name: 'Choose drawing location', exact: true });
      await chooser.waitFor();
      const choices = chooser.locator('button[data-destination]');
      assert.ok((await choices.count()) > 0);
      assert.equal(await p.locator('svg.drawing').getAttribute('viewBox'), camera);
      await p.keyboard.press('Escape');
      await chooser.waitFor({ state: 'hidden' });
      await until(async () => await source.evaluate((node) => node === document.activeElement));
      assert.equal(await p.locator(`.tree button[data-object="${sourceKey}"].selected`).count(), 1);
      assert.equal(await p.locator('svg.drawing').getAttribute('viewBox'), camera);
      await source.press('Shift+F10');
      await menu.waitFor();
      await until(async () => await locate.isEnabled());
      await locate.click();
      await chooser.waitFor();
      const destination = await choices.first().getAttribute('data-destination');
      const key = destination.slice(destination.indexOf('/') + 1);
      await choices.first().click();
      await chooser.waitFor({ state: 'hidden' });
      await until(
        async () => (await p.locator(`svg.drawing [data-object="${key}"].selected`).count()) === 1,
      );
      const after = await snapshot(p);
      for (const field of ['revision', 'dirty', 'scene'])
        assert.deepEqual(after[field], before[field]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
