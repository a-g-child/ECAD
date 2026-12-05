import { exposeDrawingPoints } from './drawing-pointer.mjs';
/** Screen grid controls and real Rust snapping share one exact workspace spacing. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerDrawingGrid({ page, until, replaceProject, baseline, project, root }) {
  const toggle = (p) => p.locator('.statusbar [data-action="drawing.grid.toggle"]');
  const settings = (p) => p.getByRole('dialog', { name: 'Drawing grid settings', exact: true });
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
  const point = (p, x, y) =>
    p.locator('svg.drawing').evaluate(
      (svg, [x, y]) => {
        const q = new DOMPoint(x, y).matrixTransform(svg.getScreenCTM());
        return { x: q.x, y: q.y };
      },
      [x, y],
    );
  async function configure(
    p,
    { spacing = '2 mm', snap = true, visible = true, style = 'lines' } = {},
  ) {
    await toggle(p).click({ button: 'right' });
    const dialog = settings(p);
    await dialog.waitFor();
    await dialog.getByRole('textbox', { name: /Grid spacing/ }).fill(spacing);
    await dialog.getByRole('checkbox', { name: 'Snap to grid', exact: true }).setChecked(snap);
    await dialog.getByRole('checkbox', { name: 'Show grid', exact: true }).setChecked(visible);
    await dialog
      .getByRole('radio', { name: style === 'dots' ? 'Dots' : 'Lines', exact: true })
      .check();
    await dialog.getByRole('button', { name: 'Apply grid settings', exact: true }).click();
    await dialog.waitFor({ state: 'hidden' });
  }
  test('Drawing grid footer toggles visibility, long-press opens settings and preferences survive reload without edits', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    const before = await snapshot(p);
    assert.equal(await toggle(p).getAttribute('aria-pressed'), 'true');
    await p.locator('svg.drawing [data-drawing-grid]').waitFor();
    await toggle(p).click();
    await until(async () => (await p.locator('svg.drawing [data-drawing-grid]').count()) === 0);
    const cancelled = await toggle(p).boundingBox();
    await p.mouse.move(cancelled.x + cancelled.width / 2, cancelled.y + cancelled.height / 2);
    await p.mouse.down();
    await p.mouse.move(cancelled.x - 40, cancelled.y - 40);
    await p.mouse.up();
    await p.waitForTimeout(550);
    assert.equal(await settings(p).isVisible(), false);
    const pos = await toggle(p).boundingBox();
    await p.mouse.move(pos.x + pos.width / 2, pos.y + pos.height / 2);
    await p.mouse.down();
    await settings(p).waitFor();
    await p.mouse.up();
    assert.equal(
      await settings(p).getByRole('checkbox', { name: 'Show grid', exact: true }).isChecked(),
      false,
    );
    await settings(p)
      .getByRole('textbox', { name: /Grid spacing/ })
      .fill('0');
    await settings(p).getByRole('button', { name: 'Apply grid settings', exact: true }).click();
    assert.equal(await settings(p).isVisible(), true);
    await p.keyboard.press('Escape');
    await configure(p);
    assert.equal(
      await p.locator('svg.drawing [data-grid-spacing]').getAttribute('data-grid-spacing'),
      '2000',
    );
    assert.ok((await p.locator('svg.drawing [data-drawing-grid] pattern path').count()) > 0);
    await toggle(p).focus();
    await p.keyboard.press('Shift+F10');
    await settings(p).waitFor();
    await p.keyboard.press('Escape');
    const after = await snapshot(p);
    assert.deepEqual(after.revision, before.revision);
    assert.deepEqual(after.scene, before.scene);
    const beforeBounds = await p.locator('.canvas').boundingBox();
    const screen = await point(p, 50, 30);
    await p.mouse.move(screen.x, screen.y);
    await p.mouse.wheel(0, -250);
    assert.deepEqual(await p.locator('.canvas').boundingBox(), beforeBounds);
    assert.equal(await p.locator('svg.drawing [data-drawing-grid] pattern').getAttribute('x'), '0');
    await p.screenshot({ path: resolve(root, 'target/ui/drawing-grid.png') });
    await p.reload();
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
    assert.equal(
      await p.locator('svg.drawing [data-grid-spacing]').getAttribute('data-grid-spacing'),
      '2000',
    );
    assert.equal(await toggle(p).getAttribute('aria-pressed'), 'true');
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
  test('Grid intensity independently adjusts major and minor dots and lines and survives reload', async () => {
    const p = await page({ electrical: false });
    const dialog = settings(p);
    const major = dialog.getByRole('slider', { name: 'Major intensity' });
    const minor = dialog.getByRole('slider', { name: 'Minor intensity' });
    for (const style of ['Dots', 'Lines']) {
      await toggle(p).click({ button: 'right' });
      assert.equal(await major.inputValue(), style === 'Dots' ? '50' : '100');
      assert.equal(await minor.inputValue(), style === 'Dots' ? '50' : '0');
      await dialog.getByRole('radio', { name: style, exact: true }).check();
      await major.press(style === 'Dots' ? 'End' : 'Home');
      await minor.press(style === 'Dots' ? 'Home' : 'End');
      await dialog.getByRole('button', { name: 'Apply grid settings' }).click();
      const dots = style === 'Dots';
      const marks = p.locator(
        'svg.drawing [data-drawing-grid] pattern ' + (dots ? 'circle' : 'path'),
      );
      const alpha = (mark) =>
        mark.evaluate((node) => {
          const ctx = document.createElement('canvas').getContext('2d');
          ctx.fillStyle = getComputedStyle(node)[node.tagName === 'circle' ? 'fill' : 'stroke'];
          ctx.fillRect(0, 0, 1, 1);
          return ctx.getImageData(0, 0, 1, 1).data[3];
        });
      assert.equal(await alpha(marks.first()), dots ? 255 : 0);
      assert.equal(await alpha(marks.nth(1)), dots ? 0 : 255);
      await p.reload();
      await p.locator('svg.drawing [data-drawing-grid]').waitFor();
    }
    await toggle(p).click({ button: 'right' });
    assert.equal(await major.inputValue(), '0');
    assert.equal(await minor.inputValue(), '100');
    await major.press('End');
    await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
    await toggle(p).click({ button: 'right' });
    assert.equal(await major.inputValue(), '0');
    await p.close();
  });
  test('Drawing grid spacing controls pointer placement while visibility and snap enablement stay independent', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
    await configure(p, { visible: false });
    const initial = await snapshot(p);
    const old = new Set(initial.scene.map((r) => r.target.id));
    await p.getByRole('button', { name: 'Draw line', exact: true }).click();
    await p.locator('svg[data-primitive-tool="line"]').waitFor();
    await exposeDrawingPoints(p, [
      [40.8, -25.2],
      [80.9, -35.1],
    ]);
    const a = await point(p, 40.8, -25.2),
      b = await point(p, 80.9, -35.1);
    await p.mouse.click(a.x, a.y);
    await p.mouse.click(b.x, b.y);
    await until(async () => (await snapshot(p)).scene.some((r) => !old.has(r.target.id)));
    const line = (await snapshot(p)).scene.find((r) => !old.has(r.target.id));
    assert.deepEqual(line.points, [
      [40, -26],
      [80, -36],
    ]);
    assert.equal(await p.locator('svg.drawing [data-drawing-grid]').count(), 0);
    await configure(p, { snap: false });
    const old2 = new Set((await snapshot(p)).scene.map((r) => r.target.id));
    await p.getByRole('button', { name: 'Draw line', exact: true }).click();
    await p.locator('svg[data-primitive-tool="line"]').waitFor();
    await exposeDrawingPoints(p, [
      [50.8, -45.2],
      [90.9, -55.1],
    ]);
    const c = await point(p, 50.8, -45.2),
      d = await point(p, 90.9, -55.1);
    await p.mouse.click(c.x, c.y);
    await p.mouse.click(d.x, d.y);
    await until(async () => (await snapshot(p)).scene.some((r) => !old2.has(r.target.id)));
    const raw = (await snapshot(p)).scene.find((r) => !old2.has(r.target.id));
    for (const [i, expected] of [
      [0, [50.8, -45.2]],
      [1, [90.9, -55.1]],
    ])
      for (let axis = 0; axis < 2; axis++)
        assert.ok(Math.abs(raw.points[i][axis] - expected[axis]) < 0.002);
    await configure(p, { snap: true });
    const old3 = new Set((await snapshot(p)).scene.map((r) => r.target.id));
    await p.getByRole('button', { name: 'Draw line', exact: true }).click();
    await p.locator('svg[data-primitive-tool="line"]').waitFor();
    await exposeDrawingPoints(p, [
      [110.8, -45.2],
      [130.9, -55.1],
    ]);
    const e = await point(p, 110.8, -45.2),
      f = await point(p, 130.9, -55.1);
    await p.keyboard.down('Alt');
    await p.mouse.click(e.x, e.y);
    await p.mouse.click(f.x, f.y);
    await p.keyboard.up('Alt');
    await until(async () => (await snapshot(p)).scene.some((r) => !old3.has(r.target.id)));
    const bypassed = (await snapshot(p)).scene.find((r) => !old3.has(r.target.id));
    assert.ok(Math.abs(bypassed.points[0][0] - 110.8) < 0.002);
    assert.ok(Math.abs(bypassed.points[1][1] + 55.1) < 0.002);
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
}
