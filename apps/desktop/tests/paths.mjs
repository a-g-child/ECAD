import { exposeDrawingPoints } from './drawing-pointer.mjs';
/** Retained graphical path placement against the real document and temporary saved project. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerPathTests({
  page,
  button,
  until,
  pressAction,
  bounds,
  input,
  root,
  project,
  replaceProject,
}) {
  const x = (p) => p.getByRole('textbox', { name: 'Path X (µm)', exact: true });
  const y = (p) => p.getByRole('textbox', { name: 'Path Y (µm)', exact: true });
  const count = async (p, n) =>
    until(async () => (await p.locator('.path-count').innerText()) === `${n} points`);
  async function start(p) {
    await p.locator('.canvas').focus();
    await p.keyboard.press('p');
    await x(p).waitFor();
    await until(async () => !(await button(p, 'Add point').isDisabled()));
  }
  async function point(p, px, py, n) {
    await x(p).fill(String(px));
    await y(p).fill(String(py));
    await y(p).press('Enter');
    await count(p, n);
  }
  async function screen(p, point) {
    return p.locator('svg.drawing').evaluate((svg, p) => {
      const q = new DOMPoint(...p).matrixTransform(svg.getScreenCTM());
      return { x: q.x, y: q.y };
    }, point);
  }
  test('P accepts exact vertices, revises the draft, then saves one whole movable/rotatable path with one undo step', async () => {
    const p = await page();
    const before = await bounds(p);
    await start(p);
    await p.setViewportSize({ width: 960, height: 680 });
    const narrow = await bounds(p),
      cancel = await button(p, 'Cancel').boundingBox();
    assert.ok(cancel.x + cancel.width <= narrow.x + narrow.width);
    assert.ok((await x(p).boundingBox()).width >= 48);
    assert.equal(await p.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
    await p.setViewportSize({ width: 1360, height: 880 });
    assert.equal(await button(p, 'Finish').isDisabled(), true);
    await point(p, 10000, -25000, 1);
    await point(p, 40000, -25000, 2);
    await point(p, 40000, -5000, 3);
    await p.locator('.canvas').focus();
    await p.keyboard.press('Backspace');
    await count(p, 2);
    await until(async () => (await p.locator('.path-rubber').count()) === 1);
    const ghost = p.locator('svg .move-preview[data-object^="polyline:"]');
    assert.equal(await ghost.locator('.ink').getAttribute('points'), '10,-25 40,-25');
    assert.doesNotMatch(await p.title(), /^●/);
    assert.deepEqual(await bounds(p), before);
    const key = await ghost.getAttribute('data-object');
    await p.screenshot({ path: resolve(root, 'target/ui/path-placement.png') });
    await p.locator('.canvas').focus();
    await p.keyboard.press('Enter');
    await p.waitForFunction(
      () =>
        document.querySelector('.status-message')?.textContent ===
        'Graphical path created · one undo operation',
    );
    await input(p, 'stroke_width').waitFor();
    assert.equal(await input(p, 'stroke_width').inputValue(), '250');
    assert.equal(
      await p.locator(`svg [data-object="${key}"] .ink`).getAttribute('points'),
      '10,-25 40,-25',
    );
    await pressAction(p, 'Save project', 'Project saved');
    const saved = JSON.parse(await readFile(project(), 'utf8'));
    assert.deepEqual(saved.drawing.polylines.find((v) => `polyline:${v.id}` === key).points_um, [
      [10000, -25000],
      [40000, -25000],
    ]);
    assert.equal(saved.conductors.length, 2);
    await p.locator('.canvas').focus();
    await p.keyboard.press('m');
    await p.getByRole('textbox', { name: 'Move X (µm)', exact: true }).fill('20000');
    await p.getByRole('textbox', { name: 'Move Y (µm)', exact: true }).fill('-15000');
    await until(async () => !(await button(p, 'Apply').isDisabled()));
    await button(p, 'Apply').click();
    await p.waitForFunction(
      () =>
        document.querySelector('.status-message')?.textContent ===
        'Selection moved · one undo operation',
    );
    assert.equal(
      await p.locator(`svg [data-object="${key}"] .ink`).getAttribute('points'),
      '20,-15 50,-15',
    );
    await pressAction(p, 'Undo', 'Undo complete');
    await p.locator('.canvas').focus();
    await p.keyboard.press('r');
    await p.getByRole('textbox', { name: 'Pivot X (µm)', exact: true }).waitFor();
    await until(
      async () =>
        (await p.locator(`svg [data-object="${key}"] .ink`).getAttribute('points')) ===
        '10,-25 10,5',
    );
    await p.locator('.canvas').focus();
    await p.keyboard.press('Escape');
    await p.waitForFunction(
      () => document.querySelector('.status-message')?.textContent === 'Transform cancelled',
    );
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await p.locator(`svg [data-object="${key}"]`).count(), 0);
    await pressAction(p, 'Redo', 'Redo complete');
    assert.equal(
      await p.locator(`svg [data-object="${key}"] .ink`).getAttribute('points'),
      '10,-25 40,-25',
    );
    await pressAction(p, 'Undo', 'Undo complete');
    await pressAction(p, 'Save project', 'Project saved');
    assert.deepEqual(await bounds(p), before);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('rapid clicks retain their coordinates while preview responses are delayed and Enter finishes the accepted path', async () => {
    const p = await page();
    await start(p);
    await p.route('**/bridge', async (route) => {
      if (route.request().postDataJSON()?.type === 'preview_path') {
        const response = await route.fetch();
        await new Promise((resolve) => setTimeout(resolve, 60));
        await route.fulfill({ response });
      } else await route.continue();
    });
    await exposeDrawingPoints(p, [
      [10, -20],
      [25, -20],
      [25, -5],
    ]);
    for (const point of [
      [10, -20],
      [25, -20],
      [25, -5],
    ]) {
      const q = await screen(p, point);
      await p.mouse.click(q.x, q.y);
    }
    await p.keyboard.press('Enter');
    await p.waitForFunction(
      () =>
        document.querySelector('.status-message')?.textContent ===
        'Graphical path created · one undo operation',
    );
    const path = p.locator('svg g.selected[data-object^="polyline:"] .ink');
    assert.equal(await path.getAttribute('points'), '10,-20 25,-20 25,-5');
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await p.locator('svg [data-object^="polyline:"]').count(), 0);
    assert.doesNotMatch(await p.title(), /^●/);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('path placement captures an off-grid diagonal intersection', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(original);
    const p = await page();
    try {
      for (const [ax, ay, bx, by] of [
        [10000, -21250, 50000, -21250],
        [13250, -30250, 34250, -9250],
      ]) {
        await start(p);
        await point(p, ax, ay, 1);
        await point(p, bx, by, 2);
        await button(p, 'Finish').click();
        await x(p).waitFor({ state: 'hidden' });
      }
      await button(p, 'Toggle drawing grid').click({ button: 'right' });
      const grid = p.getByRole('dialog', { name: 'Drawing grid settings', exact: true });
      await grid.getByRole('checkbox', { name: 'Snap to grid', exact: true }).uncheck();
      await grid.getByRole('button', { name: 'Apply grid settings', exact: true }).click();
      await grid.waitFor({ state: 'hidden' });
      await start(p);
      await exposeDrawingPoints(p, [[22.25, -21.25]]);
      const q = await screen(p, [22.25, -21.25]);
      await p.mouse.move(q.x + 1, q.y + 1);
      await p.waitForFunction(() =>
        document.querySelector('.status-message')?.textContent?.includes('Intersection snap'),
      );
      const sources = p.locator('svg.drawing .sheet-snap-source > .ink');
      assert.deepEqual(
        (
          await sources.evaluateAll((nodes) => nodes.map((node) => node.getAttribute('points')))
        ).sort(),
        ['10,-21.25 50,-21.25', '13.25,-30.25 34.25,-9.25'],
      );
      const marker = p.locator('svg.drawing .snap-marker');
      assert.equal(await marker.getAttribute('data-snap-kind'), 'Intersection');
      assert.match(await marker.getAttribute('transform'), /^translate\(22\.25 -21\.25\) scale\(/);
      const markerScale = await marker.evaluate((node) => node.getScreenCTM().a);
      assert.ok(Math.abs(markerScale - 1) < 0.001);
      const svg = p.locator('svg.drawing');
      const oldBox = await svg.getAttribute('viewBox');
      await p.mouse.wheel(0, -80);
      await until(async () => (await svg.getAttribute('viewBox')) !== oldBox);
      assert.ok(Math.abs((await marker.evaluate((node) => node.getScreenCTM().a)) - 1) < 0.001);
      const snapped = await screen(p, [22.25, -21.25]);
      // Outside capture, an acquired intersection stays held at the same exact coordinate.
      const pointerSnap = async (offset) => {
        const response = p.waitForResponse((reply) => {
          const request = reply.request().postDataJSON();
          return (
            reply.url().endsWith('/bridge') &&
            request?.type === 'preview_path' &&
            request.placement.exact === false
          );
        });
        await p.mouse.move(snapped.x + offset, snapped.y);
        return (await (await response).json()).ok.path;
      };
      const held = await pointerSnap(-12);
      assert.equal(held.snap, 'Intersection');
      assert.equal(held.x, '22250');
      assert.equal((await pointerSnap(-18)).snap, null);
      await marker.waitFor({ state: 'detached' });
      assert.equal((await pointerSnap(-12)).snap, null);
      assert.equal((await pointerSnap(-6)).snap, 'Intersection');
      await marker.waitFor({ state: 'attached' });
      await p.mouse.click(snapped.x - 12, snapped.y);
      await count(p, 1);
      await point(p, 38000, -42000, 2);
      await button(p, 'Finish').click();
      await x(p).waitFor({ state: 'hidden' });
      await p
        .locator('svg g.selected[data-object^="polyline:"] .ink[points="22.25,-21.25 38,-42"]')
        .waitFor();
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('path snapping/cycling/suppression, empty draft Backspace and in-flight cancellation preserve document and redo', async () => {
    const p = await page();
    const redo = await button(p, 'Redo').isDisabled();
    await start(p);
    await exposeDrawingPoints(p, [[100, 0]]);
    const q = await screen(p, [100, 0]);
    await p.mouse.move(q.x, q.y);
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.includes('Terminal snap'),
    );
    await p.keyboard.press('Tab');
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.includes('Endpoint snap'),
    );
    await p.keyboard.down('Alt');
    await until(async () => (await p.locator('.snap-marker').count()) === 0);
    await p.keyboard.up('Alt');
    await until(async () => (await p.locator('.snap-marker').count()) === 1);
    await p.mouse.click(q.x, q.y);
    await count(p, 1);
    await p.keyboard.press('Backspace');
    await count(p, 0);
    await p.keyboard.press('Enter');
    await p.waitForFunction(() =>
      document
        .querySelector('.status-message')
        ?.textContent?.startsWith('Accept at least two points'),
    );
    assert.equal(await x(p).isVisible(), true);
    assert.equal(await button(p, 'Finish').isDisabled(), true);
    await p.keyboard.press('Escape');
    await p.waitForFunction(
      () => document.querySelector('.status-message')?.textContent === 'Path cancelled',
    );
    await start(p);
    await p.route('**/bridge', async (route) => {
      if (route.request().postDataJSON()?.type === 'preview_path') {
        const response = await route.fetch();
        await new Promise((resolve) => setTimeout(resolve, 100));
        await route.fulfill({ response });
      } else await route.continue();
    });
    await x(p).fill('10000');
    await x(p).press('Escape');
    await p.waitForFunction(
      () => document.querySelector('.status-message')?.textContent === 'Path cancelled',
    );
    assert.equal(
      await p.locator('svg .path-rubber, svg .path-vertex, svg .path-cursor').count(),
      0,
    );
    assert.equal(await button(p, 'Redo').isDisabled(), redo);
    assert.doesNotMatch(await p.title(), /^●/);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('path guidance keeps native disclosure keys, validates locally and retains point-by-point progress', async () => {
    const p = await page();
    try {
      await p.setViewportSize({ width: 960, height: 640 });
      await start(p);
      const panel = p.getByRole('dialog', { name: 'Draw path', exact: true });
      await panel.waitFor();
      assert.match(await panel.locator('.placement-stage').textContent(), /Start the path/);
      const summary = panel.getByText('Exact position', { exact: true });
      await summary.focus();
      await p.keyboard.press('Enter');
      assert.equal(await x(p).isVisible(), false);
      assert.equal(await panel.isVisible(), true);
      await p.keyboard.press('Space');
      assert.equal(await x(p).isVisible(), true);
      await point(p, 10000, -20000, 1);
      assert.match(await panel.locator('.placement-stage').textContent(), /next point/);
      await point(p, 20000, -10000, 2);
      assert.match(await panel.locator('.placement-stage').textContent(), /Continue or finish/);
      await x(p).fill('invalid');
      await until(async () => await panel.locator('.placement-error').isVisible());
      assert.equal(await x(p).inputValue(), 'invalid');
      assert.equal(await button(p, 'Finish').isDisabled(), true);
      await x(p).fill('20000');
      await until(async () => await button(p, 'Finish').isEnabled());
      const footer = await panel.locator('.placement-footer').boundingBox(),
        box = await panel.boundingBox();
      assert.ok(footer.y >= box.y && footer.y + footer.height <= box.y + box.height + 1);
      await summary.focus();
      await p.keyboard.press('Escape');
      await panel.waitFor({ state: 'hidden' });
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
