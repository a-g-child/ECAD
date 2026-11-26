import { clickCommand, commandControl } from './command-surface.mjs';
/** Click placement shares coalesced retained previews with drag placement and schematic text. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
export function registerTemplateClickPlacement({ page, button, until }) {
  test('template start/finish clicks preserve anchors and final delayed coordinates with exact history and cancellation', async () => {
    const p = await page({ electrical: false });
    const editor = p.getByRole('region', { name: 'Drawing template editor', exact: true });
    const ribbon = p.getByRole('tabpanel', { name: 'Template', exact: true });
    const svg = editor.locator('.template-preview');
    const art = editor.locator('[data-template-graphic]');
    const ready = () =>
      until(
        async () =>
          !(await ribbon
            .getByRole('button', { name: 'Draw template text', exact: true })
            .isDisabled()),
      );
    const command = async (name) => {
      await clickCommand(p, name, ribbon);
    };
    const point = (x, y) =>
      svg.evaluate(
        (s, [x, y]) => {
          const q = new DOMPoint(x, y).matrixTransform(s.getScreenCTM());
          return { x: q.x, y: q.y };
        },
        [x, y],
      );
    const click = async (x, y) => {
      const q = await point(x, y);
      await p.mouse.click(q.x, q.y);
    };
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await button(p, 'Drawing templates').click();
    await editor.waitFor();
    await command('New template');
    await ready();
    await command('Draw template circle');
    await until(async () => (await svg.getAttribute('data-artwork-tool')) === 'circle');
    await click(90, 60);
    const circle = editor.getByRole('group', { name: 'Circle dimensions' });
    const radius = circle.getByRole('textbox', { name: /Radius/ });
    const diameter = circle.getByRole('textbox', { name: /Diameter/ });
    await radius.fill('4 mm');
    await until(async () => (await diameter.getAttribute('placeholder')) === '8000');
    await diameter.fill('7.001 mm');
    await diameter.press('Enter');
    assert.equal(await diameter.getAttribute('aria-invalid'), 'true');
    await diameter.fill('7.5 mm');
    await until(async () => (await radius.getAttribute('placeholder')) === '3750');
    await diameter.press('Enter');
    await ready();
    assert.equal(await art.last().locator('ellipse').getAttribute('rx'), '3.75');
    await command('Undo');
    await ready();
    await command('Draw template polygon');
    await until(async () => (await svg.getAttribute('data-artwork-tool')) === 'polygon');
    await click(90, 60);
    const polygon = editor.getByRole('group', { name: 'Polygon dimensions' });
    await p.keyboard.type('5 mm');
    await p.keyboard.press('Tab');
    await p.keyboard.type('90');
    const polygonPointCount = () =>
      art
        .last()
        .locator('polyline')
        .evaluate((node) => node.points.length);
    await until(async () => (await polygonPointCount()) === 7);
    await polygon.getByRole('combobox', { name: 'Polygon sides' }).selectOption('4');
    await until(async () => (await polygonPointCount()) === 5);
    await polygon.getByRole('textbox', { name: /Angle/ }).press('Enter');
    await ready();
    const outline = await art
      .last()
      .locator('polyline')
      .evaluate((node) => Array.from(node.points, ({ x, y }) => [x, y]));
    assert.equal(outline.length, 5);
    assert.deepEqual(outline.at(-1), outline[0]);
    assert.deepEqual(
      outline[1].map((v, i) => v - outline[0][i]),
      [5, 5],
    );
    await command('Undo');
    await ready();
    for (const kind of ['line', 'rectangle', 'ellipse']) {
      await command(`Draw template ${kind}`);
      await until(async () => (await svg.getAttribute('data-artwork-tool')) === kind);
      await click(90, 60);
      assert.equal(await svg.getAttribute('data-artwork-phase'), 'finish');
      assert.equal(await svg.locator('[data-artwork-anchor]').count(), 1);
      let delayed = false;
      await p.route('**/bridge', async (route) => {
        const request = route.request().postDataJSON();
        if (request.type === 'template_geometry_preview' && request.values.edit.end && !delayed) {
          delayed = true;
          await new Promise((resolve) => setTimeout(resolve, 200));
        }
        await route.continue();
      });
      const hover = await point(50, 30);
      await p.mouse.move(hover.x, hover.y);
      await click(20, 20);
      await ready();
      await p.unrouteAll({ behavior: 'wait' });
      assert.ok(delayed);
      const graphic = art.last();
      const id = await graphic.getAttribute('data-template-graphic');
      const bounds = await graphic
        .locator('polyline,rect,ellipse')
        .first()
        .evaluate((node) => {
          const { x, y, width, height } = node.getBBox();
          return { x, y, width, height };
        });
      for (const [key, expected] of Object.entries({ x: 20, y: 20, width: 70, height: 40 }))
        assert.ok(Math.abs(bounds[key] - expected) < 0.5, kind + ' ' + key + ': ' + bounds[key]);
      await command('Undo');
      await ready();
      await command('Redo');
      await ready();
      assert.equal(await art.last().getAttribute('data-template-graphic'), id);
    }
    await command('Undo');
    await ready();
    const count = await art.count();
    await command('Draw template rectangle');
    await until(async () => (await svg.getAttribute('data-artwork-tool')) === 'rectangle');
    await click(10, 80);
    await p.route('**/bridge', async (route) => {
      if (route.request().postDataJSON().type === 'template_geometry_preview')
        await new Promise((resolve) => setTimeout(resolve, 200));
      await route.continue();
    });
    const hover = await point(40, 100);
    await p.mouse.move(hover.x, hover.y);
    await p.keyboard.press('Escape');
    await ready();
    await p.unrouteAll({ behavior: 'wait' });
    assert.equal(await art.count(), count);
    assert.equal(await svg.locator('[data-artwork-anchor]').count(), 0);
    await command('Redo');
    await ready();
    assert.equal(await art.count(), count + 1);
    await command('Draw template rectangle');
    await until(async () => (await svg.getAttribute('data-artwork-tool')) === 'rectangle');
    await click(10, 80);
    await p.mouse.move(hover.x, hover.y);
    await click(-5, 100);
    await ready();
    assert.equal(await art.count(), count + 1); // An invalid finish never commits the preceding valid preview.
    await command('Draw template rectangle');
    await until(async () => (await svg.getAttribute('data-artwork-tool')) === 'rectangle');
    await click(90, 60);
    const width = editor
      .getByRole('group', { name: 'Rectangle dimensions' })
      .getByRole('textbox', { name: /Width/ });
    await width.waitFor();
    const widthLock = editor.getByRole('button', { name: 'Lock width', exact: true });
    const candidate = await point(55, 37);
    await p.mouse.move(candidate.x, candidate.y);
    await widthLock.click();
    assert.equal(await widthLock.getAttribute('aria-pressed'), 'true');
    await widthLock.click();
    assert.equal(await widthLock.getAttribute('aria-pressed'), 'false');
    await p.keyboard.type('-9.125 mm');
    assert.equal(await width.inputValue(), '-9.125 mm');
    await click(60, 40);
    await ready();
    const rectangle = art.last().locator('rect').first();
    assert.equal(await rectangle.getAttribute('width'), '9.125');
    assert.ok(Math.abs(Number(await rectangle.getAttribute('height')) - 20) < 0.5);
    for (const locked of ['Length', 'Angle']) {
      await command('Draw template line');
      await until(async () => (await svg.getAttribute('data-artwork-tool')) === 'line');
      await click(90, 60);
      const entry = editor.getByRole('group', { name: 'Line dimensions' });
      await entry.waitFor();
      if (locked === 'Length') {
        await p.keyboard.type('10 mm');
        await click(90, 35);
      } else {
        await entry.getByRole('textbox', { name: /Angle/ }).fill('0');
        await click(90, 35);
      }
      await ready();
      const box = await art
        .last()
        .locator('polyline')
        .first()
        .evaluate((n) => {
          const { width, height } = n.getBBox();
          return [width, height];
        });
      if (locked === 'Length') {
        assert.ok(Math.abs(Math.hypot(...box) - 10) < 0.002 && box[0] < 0.5);
      } else {
        assert.ok(Math.abs(box[0] - 25) < 0.5 && box[1] === 0);
      }
      await command('Undo');
      await ready();
    }
    await command('Discard template draft');
    await editor.waitFor({ state: 'hidden' });
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
