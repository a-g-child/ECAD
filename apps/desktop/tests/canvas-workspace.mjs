import { clickCommand } from './command-surface.mjs';
/** Real editor overlay geometry, pointer isolation and non-modal text/history flow. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
export function registerCanvasWorkspace({ page, until, root }) {
  const observed = (p) =>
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
  test('canvas fills the work area beneath chrome and floating text controls preserve picking and exact undo', async () => {
    const p = await page();
    try {
      for (const [width, height] of [
        [1360, 880],
        [960, 640],
      ]) {
        await p.setViewportSize({ width, height });
        const canvas = await p.locator('.canvas').boundingBox();
        const workspace = await p.locator('.workspace').boundingBox();
        assert.deepEqual(canvas, workspace);
        assert.equal(canvas.width, width);
        const left = await p.locator('.project-pane').boundingBox();
        const right = await p.locator('.inspector-pane').boundingBox();
        assert.equal(
          await p.evaluate(
            ({ x, y }) => !!document.elementFromPoint(x, y)?.closest('.project-pane'),
            { x: left.x + 20, y: left.y + 20 },
          ),
          true,
        );
        assert.equal(
          await p.evaluate(
            ({ x, y }) => !!document.elementFromPoint(x, y)?.closest('.editor-canvas'),
            { x: left.x + left.width + 4, y: left.y + 50 },
          ),
          true,
        );
        assert.equal(await p.locator('.placement-pane > .move-bar:visible').count(), 0);
        await p.locator('.canvas').focus();
        await p.keyboard.press('f');
        await until(
          async () =>
            !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
        );
        const paper = await p.locator('.canvas .paper-boundary').boundingBox();
        const ribbon = await p.locator('.ribbon').boundingBox();
        const tabs = await p.locator('.drawing-tabs').boundingBox();
        assert.ok(paper.x >= left.x + left.width && paper.x + paper.width <= right.x);
        assert.ok(paper.y >= ribbon.y + ribbon.height && paper.y + paper.height <= tabs.y);
        const before = await observed(p);
        const camera = await p.locator('svg.drawing').getAttribute('viewBox');
        await p.locator('.canvas').focus();
        await p.keyboard.press('t');
        const panel = p.getByRole('dialog', { name: 'Place text', exact: true });
        await panel.waitFor();
        assert.equal(await panel.getAttribute('aria-modal'), 'false');
        const text = panel.getByRole('textbox', { name: 'Annotation text', exact: true });
        assert.equal(await text.evaluate((n) => n === document.activeElement), true);
        const box = await panel.boundingBox();
        assert.ok(box.x >= left.x + left.width && box.x + box.width <= right.x);
        assert.ok(box.y >= ribbon.y + ribbon.height && box.y + box.height <= tabs.y);
        assert.deepEqual(await p.locator('.canvas').boundingBox(), canvas);
        assert.equal(await p.locator('svg.drawing').getAttribute('viewBox'), camera);
        await text.fill('Floating text Ω\nSecond line');
        await panel.getByRole('textbox', { name: 'Annotation X (µm)', exact: true }).fill('10000');
        await panel.getByRole('textbox', { name: 'Annotation Y (µm)', exact: true }).fill('-20000');
        await until(
          async () => await panel.getByRole('button', { name: 'Apply', exact: true }).isEnabled(),
        );
        assert.deepEqual((await observed(p)).revision, before.revision);
        await p.screenshot({ path: resolve(root, `target/ui/canvas-text-panel-${width}.png`) });
        await text.press('ControlOrMeta+Enter');
        await panel.waitFor({ state: 'hidden' });
        await until(
          async () =>
            JSON.stringify((await observed(p)).revision) !== JSON.stringify(before.revision),
        );
        await p.locator('.quick-access [data-action="document.undo"]').click();
        await until(
          async () => JSON.stringify((await observed(p)).scene) === JSON.stringify(before.scene),
        );
        await p.locator('.canvas').focus();
        await p.keyboard.press('t');
        await panel.waitFor();
        await panel
          .getByRole('textbox', { name: 'Annotation text', exact: true })
          .fill('Cancelled text');
        const cancelBefore = await observed(p);
        await panel.getByRole('button', { name: 'Cancel', exact: true }).click();
        await panel.waitFor({ state: 'hidden' });
        assert.deepEqual((await observed(p)).revision, cancelBefore.revision);
      }
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('text guidance keeps errors local and actions visible while exact controls collapse or fields scroll', async () => {
    const p = await page();
    try {
      await p.setViewportSize({ width: 960, height: 640 });
      await p.locator('.canvas').focus();
      await p.keyboard.press('f');
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      const before = await observed(p),
        canvas = await p.locator('.canvas').boundingBox();
      await p.locator('.canvas').focus();
      await p.keyboard.press('t');
      const panel = p.getByRole('dialog', { name: 'Place text', exact: true });
      await panel.waitFor();
      await until(async () =>
        (await panel.locator('.placement-stage').textContent()).includes('Enter text'),
      );
      const text = panel.getByRole('textbox', { name: 'Annotation text', exact: true });
      await text.fill('Preserve this exact text Ω');
      const apply = panel.getByRole('button', { name: 'Apply', exact: true }),
        cancel = panel.getByRole('button', { name: 'Cancel', exact: true });
      await until(async () => await apply.isEnabled());
      assert.match(await panel.locator('.placement-stage').textContent(), /Position and place/);
      const x = panel.getByRole('textbox', { name: 'Annotation X (µm)', exact: true });
      await x.fill('invalid coordinate');
      await until(async () => await panel.locator('.placement-error').isVisible());
      assert.equal(await apply.isDisabled(), true);
      assert.equal(await x.inputValue(), 'invalid coordinate');
      assert.equal(await text.inputValue(), 'Preserve this exact text Ω');
      assert.ok((await panel.locator('.placement-error').textContent()).length > 0);
      await x.fill('12345');
      await until(async () => await apply.isEnabled());
      assert.equal(await panel.locator('.placement-error').isVisible(), false);
      await panel.getByText('Exact position', { exact: true }).click();
      assert.equal(await x.isVisible(), false);
      assert.equal(await apply.isVisible(), true);
      assert.equal(await cancel.isVisible(), true);
      await text.evaluate((node) => {
        node.style.height = '500px';
      });
      await panel.locator('.placement-body').evaluate((node) => {
        node.scrollTop = node.scrollHeight;
      });
      const panelBox = await panel.boundingBox(),
        footer = await panel.locator('.placement-footer').boundingBox();
      assert.ok(
        footer.y >= panelBox.y && footer.y + footer.height <= panelBox.y + panelBox.height + 1,
      );
      assert.deepEqual(await p.locator('.canvas').boundingBox(), canvas);
      await cancel.click();
      await panel.waitFor({ state: 'hidden' });
      const after = await observed(p);
      for (const key of ['revision', 'dirty', 'scene']) assert.deepEqual(after[key], before[key]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('shape guidance exposes a real start/finish panel and cancellation leaves the model unchanged', async () => {
    const p = await page();
    try {
      await p.locator('.canvas').focus();
      await p.keyboard.press('f');
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      assert.equal(await p.locator('.primitive-bar:visible').count(), 0);
      const before = await observed(p);
      await clickCommand(p, 'Draw rectangle');
      const panel = p.getByRole('dialog', { name: 'Draw shape', exact: true });
      await panel.waitFor();
      await until(async () =>
        (await panel.locator('.placement-stage').textContent()).includes('Rectangle start'),
      );
      const point = await p.evaluate(() => {
        const left = document.querySelector('.project-pane').getBoundingClientRect();
        const right = document.querySelector('.inspector-pane').getBoundingClientRect();
        const panel = document.querySelector('.primitive-bar').getBoundingClientRect();
        return {
          x: (left.right + right.left) / 2,
          y: Math.max(panel.bottom + 24, innerHeight * 0.65),
        };
      });
      await p.mouse.click(point.x, point.y);
      await until(async () =>
        (await panel.locator('.placement-stage').textContent()).includes('Opposite corner'),
      );
      await panel.getByRole('button', { name: 'Cancel', exact: true }).click();
      await panel.waitFor({ state: 'hidden' });
      assert.equal(await p.locator('.primitive-bar:visible').count(), 0);
      const after = await observed(p);
      for (const key of ['revision', 'scene', 'dirty']) assert.deepEqual(after[key], before[key]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
