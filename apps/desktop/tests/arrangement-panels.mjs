/** Local validation and fixed actions on real Rust-backed movement and layout previews. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { clickCommand } from './command-surface.mjs';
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
async function unchanged(p, before) {
  const after = await snapshot(p);
  for (const key of ['revision', 'dirty', 'scene']) assert.deepEqual(after[key], before[key]);
}
async function footerVisible(panel) {
  const frame = await panel.boundingBox(),
    footer = await panel.locator('.placement-footer').boundingBox();
  assert.ok(footer.y >= frame.y && footer.y + footer.height <= frame.y + frame.height + 1);
  assert.equal(await panel.evaluate((n) => n.scrollWidth > n.clientWidth), false);
}
export function registerArrangementPanels({ page, tree, label, until }) {
  test('move guidance retains invalid coordinates and native disclosure keys with fixed actions on a narrow canvas', async () => {
    const p = await page();
    try {
      await tree(p, label).click();
      await p.setViewportSize({ width: 960, height: 640 });
      const before = await snapshot(p),
        canvas = await p.locator('.canvas').boundingBox();
      await p.locator('.canvas').press('m');
      const panel = p.getByRole('dialog', { name: 'Move precisely', exact: true });
      const x = panel.getByRole('textbox', { name: 'Move X (µm)', exact: true });
      const apply = panel.getByRole('button', { name: 'Apply', exact: true });
      await x.waitFor();
      assert.match(await panel.locator('.placement-stage').textContent(), /Position selection/);
      await x.fill('invalid');
      await until(async () => await panel.locator('.placement-error').isVisible());
      assert.equal(await x.inputValue(), 'invalid');
      assert.equal(await apply.isDisabled(), true);
      await unchanged(p, before);
      await x.fill('12345');
      await until(async () => await apply.isEnabled());
      assert.equal(await panel.locator('.placement-error').isVisible(), false);
      assert.match(await panel.locator('.placement-stage').textContent(), /Review and apply/);
      const disclosure = panel.locator('summary');
      await disclosure.focus();
      await p.keyboard.press('Enter');
      assert.equal(await x.isVisible(), false);
      await unchanged(p, before);
      await p.keyboard.press('Space');
      assert.equal(await x.isVisible(), true);
      await panel.locator('.placement-guidance').evaluate((n) => {
        n.style.minHeight = '500px';
      });
      const footer = await panel.locator('.placement-footer').boundingBox();
      await panel.locator('.placement-body').evaluate((n) => {
        n.scrollTop = n.scrollHeight;
      });
      assert.deepEqual(await panel.locator('.placement-footer').boundingBox(), footer);
      await footerVisible(panel);
      assert.deepEqual(await p.locator('.canvas').boundingBox(), canvas);
      await panel.getByRole('button', { name: 'Cancel', exact: true }).click();
      await panel.waitFor({ state: 'hidden' });
      await unchanged(p, before);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('layout guidance distinguishes exact pivots, alignment and no-change distribution without moving the canvas', async () => {
    const p = await page();
    try {
      for (const index of [1, 2, 3])
        await tree(p, `anchor:${String(index).padStart(32, '0')}`).click(
          index === 1 ? {} : { modifiers: ['Shift'] },
        );
      await p.setViewportSize({ width: 960, height: 640 });
      const before = await snapshot(p),
        canvas = await p.locator('.canvas').boundingBox();
      for (const [command, kind] of [
        ['Rotate selection', 'rotate'],
        ['Mirror selection', 'mirror'],
        ['Align drawing origins', 'align'],
        ['Distribute drawing origins', 'distribute'],
      ]) {
        if (kind === 'rotate') await p.locator('.canvas').press('r');
        else await clickCommand(p, command);
        const panel = p.getByRole('dialog', { name: 'Arrange selection', exact: true });
        const apply = panel.getByRole('button', { name: 'Apply', exact: true });
        await until(async () => await apply.isEnabled());
        if (kind === 'distribute') {
          assert.equal(await panel.locator('.placement-coordinates').isVisible(), false);
          assert.equal(
            await panel.locator('.placement-stage').textContent(),
            'Layout already matches',
          );
          assert.match(
            await panel.locator('.placement-instruction').textContent(),
            /without changing/,
          );
        } else {
          assert.equal(
            await panel.locator('summary').textContent(),
            kind === 'align' ? 'Exact alignment coordinate' : 'Exact pivot',
          );
          assert.equal(
            await panel
              .getByRole('textbox', { name: 'Pivot Y (µm)', exact: true, includeHidden: true })
              .isVisible(),
            kind !== 'align',
          );
        }
        if (kind === 'rotate') {
          const x = panel.getByRole('textbox', { name: 'Pivot X (µm)', exact: true });
          await x.fill('invalid');
          await until(async () => await panel.locator('.placement-error').isVisible());
          assert.equal(await apply.isDisabled(), true);
          assert.equal(await x.inputValue(), 'invalid');
          await x.fill('0');
          await until(async () => await apply.isEnabled());
        }
        await footerVisible(panel);
        assert.deepEqual(await p.locator('.canvas').boundingBox(), canvas);
        await panel.getByRole('button', { name: 'Cancel', exact: true }).click();
        await panel.waitFor({ state: 'hidden' });
        await unchanged(p, before);
      }
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
