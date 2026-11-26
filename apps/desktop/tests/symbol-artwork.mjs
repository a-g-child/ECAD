import { openSymbolEditor } from './symbol-fixture.mjs';
/** Rich artwork and mixed groups exercise shared controls and real Rust history. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerSymbolArtwork({ page, until, project, replaceProject, baseline, root }) {
  test('Identified artwork supports ellipse text paths pin leads and exact mixed group arrangements', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    const snapshot = () =>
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
    const model = async () => (await snapshot()).symbol_editor;
    const trace = [];
    p.on('request', (r) => {
      if (r.url().endsWith('/bridge') && r.postDataJSON()?.type !== 'snapshot')
        trace.push(r.postDataJSON());
    });
    try {
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await openSymbolEditor(p);
      await p.getByRole('tab', { name: 'Symbol', exact: true }).click();
      const svg = p.locator('#symbol-editor-panel svg.symbol-preview');
      const pointer = async (x, y, click) => {
        const q = await svg.evaluate(
          (s, [x, y]) => {
            const q = new DOMPoint(x, y).matrixTransform(s.getScreenCTM());
            return { x: q.x, y: q.y };
          },
          [x, y],
        );
        if (click) await p.mouse.click(q.x, q.y);
        else await p.mouse.move(q.x, q.y);
      };
      const click = (x, y) => pointer(x, y, true);
      const draw = async (kind) => {
        await p.locator(`[data-action="symbol.draw.${kind}"]`).first().click();
        await p.locator(`#symbol-editor-panel[data-tool="${kind}"]`).waitFor();
      };
      const initial = await model();
      await draw('polygon');
      await click(2, 12);
      await p.getByRole('combobox', { name: 'Polygon sides' }).selectOption('5');
      const polygonFields = p.getByRole('group', { name: 'Polygon dimensions' });
      await polygonFields.getByRole('textbox', { name: /Radius/ }).fill('4 mm');
      await click(8, 12);
      await until(async () => (await model()).artwork.length === initial.artwork.length + 1);
      const polygon = (await model()).artwork.at(-1).shape;
      assert.equal(polygon.kind, 'path');
      assert.equal(polygon.points.length, 6);
      assert.deepEqual(polygon.points[0], ['6000', '12000']);
      assert.deepEqual(polygon.points.at(-1), polygon.points[0]);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await model()).artwork.length === initial.artwork.length);
      const dimensions = p.getByRole('group', { name: 'Symbol shape dimensions' });
      // Create two crossing strokes, then start a third just beside their intersection.
      for (const [i, coords] of [
        [-2, 12, 8, 12],
        [0, 9, 7, 16],
      ].entries()) {
        await draw('line');
        await click(coords[0], coords[1]);
        await click(coords[2], coords[3]);
        await until(async () => (await model()).artwork.length === initial.artwork.length + i + 1);
      }
      const [horizontal, diagonal] = (await model()).artwork.slice(-2).map(({ id }) => id);
      const sources = () =>
        svg
          .locator('[data-snap-source]')
          .evaluateAll((nodes) => nodes.map((node) => node.dataset.symbolArtwork).sort());
      const snapMarker = svg.locator('.symbol-snap-marker');
      const hint = p.locator('.symbol-snap-hint');
      const endpoint = hint.filter({ hasText: /^Endpoint$/ });
      const endpointScreen = () =>
        svg.evaluate((node) => {
          const q = new DOMPoint(8, 12).matrixTransform(node.getScreenCTM());
          return { x: q.x, y: q.y };
        });
      const endpointOffset = async (pixels) => {
        const q = await endpointScreen();
        await p.mouse.move(q.x + pixels, q.y);
      };
      for (const zoom of [0, -210]) {
        if (zoom) {
          await endpointOffset(0);
          const box = await svg.getAttribute('viewBox');
          await p.mouse.wheel(0, zoom);
          await until(async () => (await svg.getAttribute('viewBox')) !== box);
        }
        await draw('line');
        await endpointOffset(10);
        await hint.waitFor({ state: 'hidden' });
        await endpointOffset(6);
        await endpoint.waitFor();
        await endpointOffset(10);
        assert.equal(await endpoint.isVisible(), true);
        assert.deepEqual(await sources(), [horizontal]);
        assert.match(await snapMarker.getAttribute('transform'), /^translate\(8 12\) scale\(/);
        await endpointOffset(14);
        await hint.waitFor({ state: 'hidden' });
        await endpointOffset(10);
        assert.equal(await hint.isVisible(), false);
        await p.keyboard.press('Escape');
      }
      await endpointOffset(0);
      const zoomed = await svg.getAttribute('viewBox');
      await p.mouse.wheel(0, 210);
      await until(async () => (await svg.getAttribute('viewBox')) !== zoomed);
      await draw('line');
      await endpointOffset(6);
      await endpoint.waitFor();
      await endpointOffset(10);
      const held = await endpointScreen();
      await p.mouse.click(held.x + 10, held.y);
      await pointer(3.55, 12.55, false);
      await hint.filter({ hasText: /^Midpoint\b/ }).waitFor();
      await pointer(3.25, 12.25, false);
      await hint.filter({ hasText: '1/2' }).waitFor();
      const firstTarget = await hint.textContent();
      const firstGlyph = await snapMarker.getAttribute('d');
      await p.keyboard.press(']');
      await hint.filter({ hasText: '2/2' }).waitFor();
      assert.notEqual(await snapMarker.getAttribute('d'), firstGlyph);
      await p.keyboard.press('[');
      await hint.filter({ hasText: '1/2' }).waitFor();
      assert.equal(await hint.textContent(), firstTarget);
      await p.keyboard.press(']');
      await hint.filter({ hasText: '2/2' }).waitFor();
      const end = (await hint.textContent()).includes('Intersection')
        ? ['3000', '12000']
        : ['3500', '12500'];
      await click(3.25, 12.25);
      await until(async () => (await model()).artwork.length === initial.artwork.length + 3);
      assert.deepEqual((await model()).artwork.at(-1).shape.points, [['8000', '12000'], end]);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await model()).artwork.length === initial.artwork.length + 2);
      await draw('line');
      await pointer(3.1, 12.1, false);
      const crossing = p.locator('.symbol-snap-hint').filter({ hasText: 'Intersection' });
      await hint.filter({ hasText: 'Intersection · Midpoint' }).waitFor();
      await crossing.waitFor();
      assert.deepEqual(await sources(), [horizontal, diagonal].sort());
      assert.equal(await snapMarker.getAttribute('data-snap-kind'), 'Intersection');
      assert.match(await snapMarker.getAttribute('transform'), /^translate\(3 12\) scale\(/);
      await p.keyboard.down('Alt');
      await pointer(3.15, 12.1, false);
      await crossing.waitFor({ state: 'hidden' });
      assert.deepEqual(await sources(), []);
      assert.equal(await snapMarker.count(), 0);
      await p.keyboard.up('Alt');
      await click(3.1, 12.1);
      await click(6, 15);
      await until(async () => (await model()).artwork.length === initial.artwork.length + 3);
      assert.deepEqual((await model()).artwork.at(-1).shape.points[0], ['3000', '12000']);
      for (const remaining of [2, 1, 0]) {
        await p.locator('.quick-access [data-action="document.undo"]').click();
        await until(
          async () => (await model()).artwork.length === initial.artwork.length + remaining,
        );
      }
      await draw('line');
      await click(2, 12);
      await dimensions
        .getByRole('combobox', { name: 'Line endpoint snap' })
        .selectOption('polar45');
      await pointer(8, 17, false);
      await hint.filter({ hasText: 'Polar 45°' }).waitFor();
      await click(8, 17);
      await until(async () => (await model()).artwork.length === initial.artwork.length + 1);
      const [origin, tracked] = (await model()).artwork.at(-1).shape.points;
      assert.ok(Number(tracked[0]) > Number(origin[0]));
      assert.equal(Number(tracked[0]) - Number(origin[0]), Number(tracked[1]) - Number(origin[1]));
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await model()).artwork.length === initial.artwork.length);
      await draw('line');
      await click(2, 12);
      const mode = dimensions.getByRole('combobox', { name: 'Line endpoint snap' });
      assert.equal(await mode.inputValue(), 'polar45');
      await mode.selectOption('');
      await p.locator('#symbol-editor-panel').focus();
      const guide = svg.locator('.draft-alignment-guide[data-alignment="vertical"]');
      await pointer(2.12, 19, false);
      await guide.waitFor({ state: 'attached' });
      assert.equal(await guide.getAttribute('x1'), '2');
      await pointer(4, 19, false);
      await guide.waitFor({ state: 'detached' });
      await pointer(2.12, 19, false);
      await guide.waitFor({ state: 'attached' });
      await click(2.12, 19);
      await until(async () => (await model()).artwork.length === initial.artwork.length + 1);
      const [guideStart, guideFinish] = (await model()).artwork.at(-1).shape.points;
      assert.notEqual(guideFinish[0], guideStart[0]);
      await guide.waitFor({ state: 'detached' });
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await model()).artwork.length === initial.artwork.length);
      await p.keyboard.press('Escape');
      await until(async () => !(await p.locator('#symbol-editor-panel').getAttribute('data-tool')));
      for (const typed of [false, true]) {
        await draw('circle');
        await click(2, 12);
        if (typed) {
          await p.keyboard.press('Tab');
          const radius = p
            .getByRole('group', { name: 'Circle dimensions' })
            .getByRole('textbox', { name: /Radius/ });
          await radius.fill('2.125 mm');
          await radius.press('Enter');
        } else await click(5, 16);
        await until(async () => (await model()).artwork.length === initial.artwork.length + 1);
        const circle = (await model()).artwork.at(-1);
        assert.deepEqual(
          circle.shape,
          typed
            ? { kind: 'ellipse', a: ['-125', '9875'], b: ['4125', '14125'] }
            : { kind: 'ellipse', a: ['-3000', '7000'], b: ['7000', '17000'] },
        );
        await p
          .locator('.symbol-tree')
          .getByRole('button', { name: 'Circle', exact: true })
          .waitFor();
        if (typed) {
          await draw('line');
          const hint = p.locator('.symbol-snap-hint');
          await pointer(2.1, 12.1, false);
          await hint.filter({ hasText: 'Centre' }).waitFor();
          await click(2.1, 12.1);
          await pointer(4.2, 12.1, false);
          await hint.filter({ hasText: 'Quadrant' }).waitFor();
          await click(4.2, 12.1);
          await until(async () => (await model()).artwork.length === initial.artwork.length + 2);
          assert.deepEqual((await model()).artwork.at(-1).shape.points, [
            ['2000', '12000'],
            ['4125', '12000'],
          ]);
          await p.locator('.quick-access [data-action="document.undo"]').click();
          await until(async () => (await model()).artwork.length === initial.artwork.length + 1);
          await p
            .locator('.symbol-tree')
            .getByRole('button', { name: 'Circle', exact: true })
            .click();
        }
        if (!typed) {
          await draw('line');
          await click(12, 12);
          await dimensions
            .getByRole('combobox', { name: 'Line endpoint snap' })
            .selectOption('tangent');
          await pointer(4.6, 16.4, false);
          await p.locator('.symbol-snap-hint').filter({ hasText: 'Tangent' }).waitFor();
          await click(4.6, 16.4);
          await until(async () => (await model()).artwork.length === initial.artwork.length + 2);
          assert.deepEqual((await model()).artwork.at(-1).shape.points, [
            ['12000', '12000'],
            ['4500', '16330'],
          ]);
          await p.locator('.quick-access [data-action="document.undo"]').click();
          await until(async () => (await model()).artwork.length === initial.artwork.length + 1);
          // A 3:4 diagonal cuts the 5 mm circle at (5,16), between its quadrants.
          await draw('line');
          await click(-1, 8);
          await click(8, 20);
          await until(async () => (await model()).artwork.length === initial.artwork.length + 2);
          await draw('line');
          await pointer(5.1, 16.1, false);
          await crossing.waitFor();
          await click(5.1, 16.1);
          await click(8, 14);
          await until(async () => (await model()).artwork.length === initial.artwork.length + 3);
          assert.deepEqual((await model()).artwork.at(-1).shape.points[0], ['5000', '16000']);
          for (const remaining of [2, 1]) {
            await p.locator('.quick-access [data-action="document.undo"]').click();
            await until(
              async () => (await model()).artwork.length === initial.artwork.length + remaining,
            );
          }
          await p
            .locator('.symbol-tree')
            .getByRole('button', { name: 'Circle', exact: true })
            .click();
        }
        const radius = p.getByRole('spinbutton', { name: /Circle radius/ });
        await radius.fill('3 mm');
        await p.getByRole('button', { name: 'Apply symbol properties', exact: true }).click();
        await until(async () => (await model()).artwork.at(-1).shape.a[0] === '-1000');
        assert.deepEqual((await model()).artwork.at(-1).shape.b, ['5000', '15000']);
        await p.locator('.quick-access [data-action="document.undo"]').click();
        await until(async () => (await model()).artwork.at(-1).shape.a[0] === circle.shape.a[0]);
        await p.locator('.quick-access [data-action="document.undo"]').click();
        await until(async () => (await model()).artwork.length === initial.artwork.length);
      }
      for (const kind of ['line', 'rectangle', 'ellipse']) {
        await draw(kind);
        await click(2, 12);
        if (kind === 'line') await p.keyboard.press('Tab');
        else if (kind !== 'rectangle')
          await dimensions.getByRole('button', { name: 'Dimensions…' }).click();
        const values = (
          kind === 'ellipse'
            ? dimensions
            : p.getByRole('group', {
                name: kind === 'line' ? 'Line dimensions' : 'Rectangle dimensions',
              })
        ).getByRole('textbox');
        await values.first().fill(kind === 'line' ? '0 mm' : '-3.625 mm');
        await values.last().fill(kind === 'line' ? '90' : '2.875 mm');
        if (kind === 'line') {
          await values.last().press('Enter');
          assert.equal(await values.first().getAttribute('aria-invalid'), 'true');
          await values.first().fill('4.375 mm');
        }
        await values.last().press('Enter');
        await until(async () => (await model()).artwork.length === initial.artwork.length + 1);
        const shape = (await model()).artwork.at(-1).shape;
        if (kind === 'ellipse') {
          assert.deepEqual(shape, { kind: 'ellipse', a: ['2000', '12000'], b: ['-1625', '14875'] });
          const width = p.getByRole('spinbutton', { name: /Ellipse width/ });
          await width.fill('6.125 mm');
          await p.getByRole('button', { name: 'Apply symbol properties', exact: true }).click();
          await until(async () => (await model()).artwork.at(-1).shape.a[0] === '4500');
          assert.deepEqual((await model()).artwork.at(-1).shape.b, shape.b);
          await p.locator('.quick-access [data-action="document.undo"]').click();
          await until(async () => (await model()).artwork.at(-1).shape.a[0] === shape.a[0]);
        } else if (kind === 'line') {
          assert.deepEqual(shape.points, [
            ['2000', '12000'],
            ['2000', '7625'],
          ]);
        } else {
          assert.deepEqual(shape.points, [
            ['-1625', '12000'],
            ['2000', '12000'],
            ['2000', '14875'],
            ['-1625', '14875'],
            ['-1625', '12000'],
          ]);
        }
        await p.locator('.quick-access [data-action="document.undo"]').click();
        await until(async () => (await model()).artwork.length === initial.artwork.length);
      }
      await draw('ellipse');
      await click(2, 12);
      await dimensions.getByRole('button', { name: 'Dimensions…' }).click();
      await dimensions.getByRole('button', { name: 'Use pointer' }).click();
      await click(10, 17);
      await until(async () => (await model()).artwork.length === initial.artwork.length + 1);
      const ellipse = (await model()).artwork.at(-1);
      assert.equal(ellipse.shape.kind, 'ellipse');
      const grips = svg.locator(
        'g[data-symbol-artwork="' + ellipse.id + '"] [data-rectangle-grip]',
      );
      await until(async () => (await grips.count()) === 4);
      const east = await svg.locator('[data-rectangle-grip="e"]').boundingBox();
      const x = east.x + east.width / 2,
        y = east.y + east.height / 2;
      await p.mouse.move(x, y);
      await p.mouse.down();
      await p.mouse.move(x + 35, y + 8, { steps: 5 });
      await p.mouse.up();
      await until(async () => (await model()).artwork.at(-1).shape.b[0] !== ellipse.shape.b[0]);
      const resized = (await model()).artwork.at(-1);
      assert.equal(resized.id, ellipse.id);
      assert.deepEqual(resized.shape.a, ellipse.shape.a);
      assert.equal(resized.shape.b[1], ellipse.shape.b[1]);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(
        async () => JSON.stringify((await model()).artwork.at(-1)) === JSON.stringify(ellipse),
      );
      await draw('text');
      const text = p.getByRole('dialog', { name: 'Insert symbol text', exact: true });
      await text
        .getByRole('textbox', { name: 'New symbol text', exact: true })
        .fill('Signal {literal}\n第二行');
      await text.getByRole('button', { name: 'Place text', exact: true }).click();
      await click(4, 22);
      await until(async () => (await model()).artwork.length === initial.artwork.length + 2);
      const item = (await model()).artwork.at(-1);
      assert.equal(item.shape.content, 'Signal {literal}\n第二行');
      await p.getByRole('textbox', { name: 'Symbol text', exact: true }).fill('Updated {literal}');
      await p.getByRole('button', { name: 'Apply symbol properties', exact: true }).click();
      await until(async () => (await model()).artwork.at(-1).shape.content === 'Updated {literal}');
      await p
        .getByRole('spinbutton', { name: 'Symbol text height (µm)', exact: true })
        .fill('3.5 mm');
      await p
        .getByRole('spinbutton', { name: 'Symbol text height (µm)', exact: true })
        .press('Enter');
      await until(
        async () => (await model()).artwork.find((a) => a.id === item.id).shape.height === '3500',
      );
      await p.getByRole('button', { name: 'Symbol text bold', exact: true }).click();
      await until(
        async () =>
          (await model()).artwork.find((a) => a.id === item.id).shape.format.bold === true,
      );
      await p
        .getByRole('button', { name: 'Symbol text horizontal alignment: center', exact: true })
        .click();
      await until(
        async () =>
          (await model()).artwork.find((a) => a.id === item.id).shape.format.horizontal ===
          'center',
      );
      const rendered = svg.locator(`text[data-symbol-artwork="${item.id}"]`);
      assert.equal(await rendered.getAttribute('font-weight'), 'bold');
      assert.equal(await rendered.getAttribute('text-anchor'), 'middle');
      await draw('path');
      await click(14, 12);
      await click(18, 16);
      await click(22, 12);
      await p.keyboard.press('Enter');
      await until(async () => (await model()).artwork.length === initial.artwork.length + 3);
      assert.equal((await model()).artwork.at(-1).shape.points.length, 3);
      await p.getByRole('button', { name: 'Pin 1', exact: true }).click();
      await p.getByRole('combobox', { name: 'Pin facing', exact: true }).selectOption('up');
      await until(async () => (await model()).pins.find((p) => p.label === '1').facing === 'up');
      await p.getByRole('textbox', { name: 'Pin lead length (µm)', exact: true }).fill('3 mm');
      await p.getByRole('button', { name: 'Apply symbol properties', exact: true }).click();
      await until(
        async () => (await model()).pins.find((p) => p.label === '1').lead_length === '3000',
      );
      assert.equal((await model()).pins.find((p) => p.label === '1').facing, 'up');
      await p.getByRole('button', { name: 'Ellipse', exact: true }).click();
      await p.getByRole('button', { name: 'Pin 1', exact: true }).click({ modifiers: ['Shift'] });
      const before = await model();
      await p.locator('[data-action="symbol.selection.arrange"]').first().click();
      const arrange = p.getByRole('dialog', { name: 'Arrange symbol selection', exact: true });
      await arrange.getByRole('textbox', { name: 'Arrangement X (µm)', exact: true }).fill('2 mm');
      await arrange.getByRole('textbox', { name: 'Arrangement Y (µm)', exact: true }).fill('1 mm');
      await arrange.getByRole('button', { name: 'Apply arrangement', exact: true }).click();
      await until(
        async () =>
          (await model()).pins.find((p) => p.label === '1').position[0] !==
          before.pins.find((p) => p.label === '1').position[0],
      );
      const moved = await model();
      const shifted = moved.artwork.find((a) => a.id === ellipse.id);
      assert.equal(BigInt(shifted.shape.a[0]), BigInt(ellipse.shape.a[0]) + 2000n);
      assert.equal(
        BigInt(moved.pins.find((p) => p.label === '1').position[1]),
        BigInt(before.pins.find((p) => p.label === '1').position[1]) + 1000n,
      );
      assert.deepEqual(
        moved.artwork.find((a) => a.id === item.id),
        before.artwork.find((a) => a.id === item.id),
      );
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(
        async () => JSON.stringify((await model()).artwork) === JSON.stringify(before.artwork),
      );
      assert.deepEqual((await model()).pins, before.pins);
      await p.getByRole('button', { name: 'Duplicate symbol selection', exact: true }).click();
      await until(async () => (await model()).pins.length === before.pins.length + 1);
      assert.equal((await model()).artwork.length, before.artwork.length + 1);
      assert.notEqual((await model()).artwork.at(-1).id, ellipse.id);
      await p.screenshot({ path: resolve(root, 'target/ui/symbol-artwork.png') });
      assert.deepEqual(p.errors, []);
    } catch (e) {
      e.message +=
        '\n' +
        JSON.stringify({
          model: await model(),
          status: await p.locator('.status-message').textContent(),
          trace: trace.slice(-12),
        });
      throw e;
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
