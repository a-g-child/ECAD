/** Real reviews must open for the explorer's captured target without document edits. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
export function registerElectricalContextMenu({ page, until }) {
  const menu = (p) => p.getByRole('dialog', { name: 'Electrical object actions', exact: true });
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
  test('electrical explorer menus preselect real devices and support keyboard dismissal with stable identity', async () => {
    const p = await page();
    try {
      const device = p.locator('.tree button[data-object^="device:"]').first();
      const target = (await device.getAttribute('data-object')).slice('device:'.length);
      const before = await snapshot(p);
      await device.click({ button: 'right' });
      await menu(p).waitFor();
      assert.equal(
        await menu(p).getByRole('button', { name: 'Review wire endpoints…', exact: true }).count(),
        0,
      );
      await menu(p)
        .getByRole('button', { name: 'Manufacturer part mapping…', exact: true })
        .click();
      const review = p.getByRole('dialog', { name: 'Manufacturer part mapping', exact: true });
      await review.waitFor();
      assert.equal(await review.locator('.mapping-fixed-target').isVisible(), true);
      assert.equal(await review.getByLabel('Target symbol', { exact: true }).isVisible(), false);
      await review.getByRole('button', { name: 'Cancel', exact: true }).click();
      await review.waitFor({ state: 'hidden' });
      await ready(p);
      await device.click({ button: 'right' });
      await menu(p).getByRole('button', { name: 'Move to subsystem…', exact: true }).click();
      const hierarchy = p.getByRole('dialog', { name: 'Hierarchy overview and detail' });
      assert.equal(await hierarchy.getByLabel('Hierarchy operation').inputValue(), 'move_device');
      assert.equal(await hierarchy.getByLabel('Hierarchy device').inputValue(), target);
      await hierarchy.getByRole('button', { name: 'Cancel', exact: true }).click();
      await ready(p);
      await device.focus();
      await p.keyboard.press('Shift+F10');
      await menu(p).waitFor();
      // End skips unavailable commands, including Locate for equipment without a drawing.
      await until(async () => {
        await p.keyboard.press('End');
        return menu(p)
          .locator('button:not(:disabled)')
          .last()
          .evaluate((n) => n === document.activeElement);
      });
      await p.keyboard.press('Escape');
      await menu(p).waitFor({ state: 'hidden' });
      await until(async () => await device.evaluate((n) => n === document.activeElement));
      const after = await snapshot(p);
      for (const key of ['revision', 'scene', 'dirty']) assert.deepEqual(after[key], before[key]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('electrical explorer numbering captures one conductor and unfinished fields block context navigation', async () => {
    const p = await page();
    try {
      const wire = p.locator('.tree button[data-object^="conductor:"]').first();
      const id = (await wire.getAttribute('data-object')).slice('conductor:'.length);
      const before = await snapshot(p);
      await wire.click({ button: 'right' });
      await menu(p).waitFor();
      const number = menu(p).getByRole('button', { name: 'Number wire…', exact: true });
      await until(async () => await number.isEnabled());
      await number.click();
      const review = p.getByRole('dialog', { name: 'Number wires', exact: true });
      await review.waitFor();
      assert.equal(await review.locator('[data-numbering-conductor]').count(), 1);
      assert.equal(
        await review.locator('[data-numbering-conductor]').getAttribute('data-numbering-conductor'),
        id,
      );
      await review.getByRole('button', { name: 'Cancel', exact: true }).click();
      await review.waitFor({ state: 'hidden' });
      await ready(p);
      await p.locator('.tree-item[data-object="label:00000000000000000000000000000001"]').click();
      const font = p.getByRole('textbox', { name: 'Font family', exact: true });
      await font.fill('Unfinished context-menu draft');
      await until(async () => !!(await snapshot(p)).inspector_pending);
      const draft = await snapshot(p);
      await p.locator('.tree button[data-object^="device:"]').first().click({ button: 'right' });
      assert.equal(await menu(p).isVisible(), false);
      assert.equal(await font.inputValue(), 'Unfinished context-menu draft');
      const after = await snapshot(p);
      for (const key of ['revision', 'scene', 'dirty', 'inspector_pending'])
        assert.deepEqual(after[key], draft[key]);
      await font.press('Escape');
      await until(async () => !(await snapshot(p)).inspector_pending);
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
