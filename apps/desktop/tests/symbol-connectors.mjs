/** Grid-snapped label editing changes appearance, never the pin or its mapped terminal. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile, writeFile, rm } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
import { choosePlacementSymbol, openSymbolEditor } from './symbol-fixture.mjs';
export function registerSymbolConnectors({
  page,
  until,
  project,
  replaceProject,
  baseline,
  pressAction,
  root,
}) {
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
  test('Symbol canvas ink and terminal colours follow the active theme', async () => {
    const p = await page({ electrical: false });
    try {
      await openSymbolEditor(p);
      const svg = p.locator('#symbol-editor-panel svg.symbol-preview');
      const colours = async (theme) =>
        svg.evaluate((node, theme) => {
          document.documentElement.dataset.theme = theme;
          const ink = getComputedStyle(node.querySelector('.symbol-stroke')).stroke;
          const label = getComputedStyle(node.querySelector('[data-pin-label]')).fill;
          const pin = getComputedStyle(node.querySelector('[data-pin]'));
          return { ink, label, outline: pin.stroke, fill: pin.fill };
        }, theme);
      const light = await colours('light');
      const dark = await colours('dark');
      for (const palette of [light, dark]) {
        assert.equal(palette.label, palette.ink);
        assert.notEqual(palette.fill, palette.outline);
        assert.notEqual(palette.fill, 'rgb(255, 255, 255)');
      }
      assert.notEqual(light.ink, dark.ink);
      assert.notEqual(light.outline, dark.outline);
      await p.screenshot({ path: resolve(root, 'target/ui/symbol-canvas-dark.png') });
    } finally {
      await p.close();
    }
  });
  test('Symbol marquee encloses pins, crosses artwork, adds with Shift and cancels with Escape', async () => {
    const p = await page({ electrical: false });
    try {
      await openSymbolEditor(p);
      const svg = p.locator('#symbol-editor-panel svg.symbol-preview');
      const before = (await snapshot(p)).symbol_editor;
      const selected = p.locator('[data-symbol-object][aria-pressed="true"]');
      const point = (x, y) =>
        svg.evaluate(
          (node, xy) => {
            const pt = new DOMPoint(...xy).matrixTransform(node.getScreenCTM());
            return [pt.x, pt.y];
          },
          [x, y],
        );
      const drag = async (a, b, add = false, cancel = false) => {
        if (add) await p.keyboard.down('Shift');
        await p.mouse.move(...(await point(...a)));
        await p.mouse.down();
        await p.mouse.move(...(await point(...b)), { steps: 4 });
        await svg.locator('.selection-marquee.' + (b[0] >= a[0] ? 'window' : 'crossing')).waitFor();
        if (cancel) await p.keyboard.press('Escape');
        await p.mouse.up();
        if (add) await p.keyboard.up('Shift');
        await svg.locator('.selection-marquee').waitFor({ state: 'detached' });
      };
      for (const [i, pin] of before.pins.entries()) {
        const [x, y] = pin.position.map((v) => Number(v) / 1000);
        await drag([x - 2, y - 2], [x + 2, y + 2], i > 0);
        await until(async () => (await selected.count()) === i + 1);
      }
      await drag([8, -2], [12, 2], false, true);
      assert.equal(await selected.count(), before.pins.length);
      await drag([8, -2], [12, 2]);
      await until(async () => (await selected.count()) === 0);
      await drag([12, -2], [8, 2]);
      await until(async () => (await selected.count()) > 0);
      assert.equal(
        await selected
          .first()
          .getAttribute('data-symbol-object')
          .then((k) => k.startsWith('artwork:')),
        true,
      );
      assert.deepEqual((await snapshot(p)).symbol_editor.revision, before.revision);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('Five on-grid symbol pins survive a cancelled artwork resize and wire straight on the sheet', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    try {
      const drawingPoint = (svg, point) =>
        svg.evaluate((node, [x, y]) => {
          const screen = new DOMPoint(x, y).matrixTransform(node.getScreenCTM());
          return { x: screen.x, y: screen.y };
        }, point);
      const click = async (svg, point) => {
        const screen = await drawingPoint(svg, point);
        assert.ok(
          await svg.evaluate(
            (node, q) => node.contains(document.elementFromPoint(q.x, q.y)),
            screen,
          ),
          `Canvas point ${point} must be visible`,
        );
        await p.mouse.click(screen.x, screen.y);
      };
      const button = (name) => p.getByRole('button', { name, exact: true });
      await openSymbolEditor(p, { freeGeometry: false });
      await button('New symbol definition').click();
      await until(async () => (await snapshot(p)).symbol_editor.pins.length === 0);
      const symbol = p.locator('#symbol-editor-panel svg.symbol-preview');
      await button('Draw symbol rectangle').click();
      await p.locator('#symbol-editor-panel[data-tool="rectangle"]').waitFor();
      await click(symbol, [0, 0]);
      await click(symbol, [21, 11]);
      await until(async () => (await snapshot(p)).symbol_editor.artwork.length === 1);

      await p.getByRole('checkbox', { name: 'Snap pins to schematic grid' }).check();
      await button('Place symbol pin').click();
      await p.locator('#symbol-editor-panel[data-tool="pin"]').waitFor();
      const positions = [0, 5, 10, 15, 20];
      for (const [index, x] of positions.entries()) {
        await click(symbol, [x + 0.75, 15.75]);
        await symbol.locator('[data-pin]').nth(index).waitFor({ state: 'attached' });
      }
      await p.keyboard.press('Escape');
      const definition = (await snapshot(p)).symbol_editor;
      const pins = [...definition.pins].sort((a, b) => Number(a.label) - Number(b.label));
      assert.deepEqual(
        pins.map((pin) => pin.position),
        positions.map((x) => [String(x * 1000), '15000']),
      );
      assert.equal(await symbol.locator('[data-off-grid-pin]').count(), 0);

      assert.ok(definition.strokes[0].some(([x, y]) => x === '21000' && y === '11000'));
      await button('Path 1').click();
      const outline = symbol.locator('polyline.symbol-stroke[data-symbol-artwork]');
      const originalOutline = await outline.getAttribute('points');
      const grip = await symbol.locator('[data-rectangle-grip="s"]').boundingBox();
      assert.ok(grip);
      const start = { x: grip.x + grip.width / 2, y: grip.y + grip.height / 2 };
      const towardPins = await drawingPoint(symbol, [10.5, 16]);
      await p.mouse.move(start.x, start.y);
      await p.mouse.down();
      await p.mouse.move(towardPins.x, towardPins.y, { steps: 4 });
      await until(async () => (await outline.getAttribute('points')) !== originalOutline);
      await p.keyboard.press('Escape');
      await p.mouse.up();
      await until(async () => (await outline.getAttribute('points')) === originalOutline);
      const cancelled = (await snapshot(p)).symbol_editor;
      assert.deepEqual(cancelled.artwork, definition.artwork);
      assert.deepEqual(cancelled.pins, definition.pins);

      await button('Save symbol revision to project').last().click();
      await until(async () => !!(await snapshot(p)).symbol_editor.published);
      const revision = (await snapshot(p)).symbol_editor.published;
      await button('Close symbol editor').click();
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      for (const [name, y] of [
        ['-FIVE-A', 40],
        ['-FIVE-B', 65],
      ]) {
        await button('Place symbol').click();
        await choosePlacementSymbol(p, revision);
        const dialog = p.getByRole('dialog', { name: 'Place symbol', exact: true });
        await dialog.getByRole('textbox', { name: 'Designation', exact: true }).fill(name);
        await dialog.getByRole('textbox', { name: 'Origin X', exact: true }).fill('40 mm');
        await dialog.getByRole('textbox', { name: 'Origin Y', exact: true }).fill(`${y} mm`);
        await dialog.getByRole('button', { name: 'Place device', exact: true }).click();
        await until(async () =>
          (await snapshot(p)).scene.some((row) => row.shape === 'symbol' && row.label === name),
        );
      }
      const sheet = p.locator('svg.drawing');
      for (const [index, x] of positions.entries()) {
        const ends = [
          [x + 40, 55],
          [x + 40, 80],
        ];
        await button('Draw wire').click();
        await p.locator('svg[data-wire-tool="connect"]').waitFor();
        await exposeDrawingPoints(p, ends);
        await click(sheet, ends[0]);
        await click(sheet, ends[1]);
        const terminals = [`-FIVE-A:${index + 1}`, `-FIVE-B:${index + 1}`];
        const matches = (row) => row.route_terminals?.join() === terminals.join();
        await until(async () => (await snapshot(p)).scene.some(matches));
        const wire = (await snapshot(p)).scene.find(matches);
        assert.deepEqual(wire.points, ends);
        await p.locator('svg[data-wire-tool]').waitFor({ state: 'detached' });
      }
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Symbol grid and connector styles share saved previews while identifier dragging preserves pin identities', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const libraryFile = resolve(dirname(project()), 'symbols.json');
    const oldLibrary = await readFile(libraryFile).catch(() => null);
    let p;
    try {
      await rm(libraryFile, { force: true });
      await replaceProject(structuredClone(baseline()));
      p = await page({ electrical: false });
      const before = await snapshot(p);
      const sheetSettings = p.getByRole('button', {
        name: 'Toggle drawing grid',
        exact: true,
      });
      await sheetSettings.click({ button: 'right' });
      const sheetGrid = p.getByRole('dialog', { name: 'Drawing grid settings', exact: true });
      await sheetGrid.getByRole('textbox', { name: /^Grid spacing/ }).fill('7 mm');
      await sheetGrid.getByRole('button', { name: 'Apply grid settings', exact: true }).click();
      await openSymbolEditor(p, { freeGeometry: false });
      const svg = p.locator('#symbol-editor-panel svg.symbol-preview');
      await svg.locator('[data-grid-spacing="1000"]').waitFor();
      const guide = p.getByRole('checkbox', { name: 'Schematic pin grid · 7000 µm' });
      assert.equal(await guide.isChecked(), true);
      await svg.locator('[data-wiring-guide] pattern[width="7"]').waitFor({ state: 'attached' });
      const offGrid = (await snapshot(p)).symbol_editor.pins.filter((pin) =>
        pin.position.some((v) => BigInt(v) % 7000n !== 0n),
      );
      assert.ok(offGrid.length > 0);
      assert.equal(await svg.locator('[data-off-grid-pin]').count(), offGrid.length);
      const locate = p.getByRole('button', { name: /Locate (next )?off-grid pin/ });
      // Start with the symbol well outside the viewport to exercise camera recovery.
      const initialBox = (await svg.getAttribute('viewBox')).split(/\s+/).map(Number);
      const distantBox = [initialBox[0] + initialBox[2] * 3, ...initialBox.slice(1)].join(' ');
      await svg.evaluate((node, box) => node.setAttribute('viewBox', box), distantBox);
      for (const pin of [...offGrid, offGrid[0]]) {
        await locate.click();
        await p.getByText('Pin ' + pin.label + ' · nearest X', { exact: false }).waitFor();
      }
      const locatedBox = await svg.getAttribute('viewBox');
      assert.notEqual(locatedBox, distantBox);
      assert.deepEqual(locatedBox.split(/\s+/).map(Number).slice(2), initialBox.slice(2));
      await p.getByText(/nearest X/).waitFor();
      await guide.uncheck();
      assert.equal(await locate.count(), 0);
      assert.equal(await svg.locator('[data-wiring-guide]').count(), 0);
      await guide.check();
      await p.getByRole('button', { name: 'Symbol grid settings', exact: true }).click();
      const grid = p.getByRole('dialog', { name: 'Drawing grid settings', exact: true });
      assert.equal(
        await grid.getByRole('checkbox', { name: 'Snap to grid', exact: true }).isChecked(),
        true,
      );
      assert.equal(
        await grid.getByRole('checkbox', { name: 'Show grid', exact: true }).isChecked(),
        true,
      );
      await grid.getByRole('textbox', { name: /^Grid spacing/ }).fill('2 mm');
      await grid.getByRole('button', { name: 'Apply grid settings', exact: true }).click();
      const world = (x, y) =>
        svg.evaluate(
          (s, [x, y]) => {
            const p = new DOMPoint(x, y).matrixTransform(s.getScreenCTM());
            return { x: p.x, y: p.y };
          },
          [x, y],
        );
      const snapPins = p.getByRole('checkbox', { name: 'Snap pins to schematic grid' });
      assert.equal(await snapPins.isChecked(), false);
      await snapPins.check();
      await p.getByRole('button', { name: 'Place symbol pin', exact: true }).click();
      await p.locator('#symbol-editor-panel[data-tool="pin"]').waitFor();
      const clickAt = await world(9.2, 12.1);
      await p.mouse.click(clickAt.x, clickAt.y);
      await until(async () => (await snapshot(p)).symbol_editor.pins.length === 3);
      await p.locator('#symbol-editor-panel[data-tool="pin"]').waitFor();
      await p.keyboard.press('Escape');
      await until(async () => !(await p.locator('#symbol-editor-panel[data-tool]').count()));
      const added = (await snapshot(p)).symbol_editor.pins.find((pin) => pin.label === '3');
      assert.deepEqual(added.position, ['7000', '14000']);
      const start = await world(7, 14),
        end = await world(17.1, 25);
      await p.mouse.move(start.x, start.y);
      await p.mouse.down();
      await p.mouse.move(end.x, end.y, { steps: 4 });
      await p.mouse.up();
      await until(
        async () =>
          (await snapshot(p)).symbol_editor.pins
            .find((pin) => pin.id === added.id)
            .position.join() === '14000,28000',
      );
      const undo = p.locator('.quick-access [data-action="document.undo"]');
      await undo.click();
      await until(
        async () =>
          (await snapshot(p)).symbol_editor.pins
            .find((pin) => pin.id === added.id)
            .position.join() === '7000,14000',
      );
      await undo.click();
      await until(async () => (await snapshot(p)).symbol_editor.pins.length === 2);
      const line = async (a, b, alt = false) => {
        await p.getByRole('button', { name: 'Draw symbol line', exact: true }).click();
        await p.locator('#symbol-editor-panel[data-tool="line"]').waitFor();
        if (alt) await p.keyboard.down('Alt');
        const start = await world(...a),
          end = await world(...b);
        await p.mouse.click(start.x, start.y);
        await p.mouse.click(end.x, end.y);
        if (alt) await p.keyboard.up('Alt');
      };
      await line([10.2, 12.1], [14.1, 16.3]);
      await until(async () => (await snapshot(p)).symbol_editor.strokes.length === 4);
      assert.deepEqual((await snapshot(p)).symbol_editor.strokes.at(-1), [
        ['10000', '12000'],
        ['14000', '16000'],
      ]);
      await line([8.25, 14.25], [12.25, 18.25], true);
      await until(async () => (await snapshot(p)).symbol_editor.strokes.length === 5);
      const exact = (await snapshot(p)).symbol_editor.strokes.at(-1);
      assert.ok(
        Math.abs(Number(exact[0][0]) - 8250) < 30 && Math.abs(Number(exact[1][1]) - 18250) < 30,
      );
      const initial = (await snapshot(p)).symbol_editor;
      const first = initial.pins.find((pin) => pin.label === '1'),
        second = initial.pins.find((pin) => pin.label === '2');
      await p.getByRole('button', { name: 'Pin 1', exact: true }).click();
      const ready = () =>
        until(async () =>
          p
            .getByRole('textbox', { name: 'Symbol name', exact: true })
            .evaluate((e) => !e.closest('[inert]')),
        );
      const apply = async () => {
        await p.getByRole('button', { name: 'Apply symbol properties', exact: true }).click();
        await ready();
      };
      for (const shape of ['square', 'pill', 'triangle']) {
        await p.getByRole('combobox', { name: 'Connector style', exact: true }).selectOption(shape);
        await apply();
        await until(
          async () =>
            (await snapshot(p)).symbol_editor.pins.find((pin) => pin.id === first.id).marker ===
            shape,
        );
        await svg.locator(`[data-pin="${first.id}"][data-pin-marker="${shape}"]`).waitFor();
      }
      await p.getByRole('combobox', { name: 'Pin facing', exact: true }).selectOption('down');
      await until(
        async () =>
          (await snapshot(p)).symbol_editor.pins.find((pin) => pin.id === first.id).facing ===
          'down',
      );
      await ready();
      // Place the first identifier directly over the second pin's contact.
      const overlapOffset = second.position.map((v, axis) =>
        String(BigInt(v) - BigInt(first.position[axis]) + (axis === 1 ? 700n : 0n)),
      );
      await p
        .getByRole('textbox', { name: /^Identifier offset X/ })
        .fill(Number(overlapOffset[0]) / 1000 + ' mm');
      await p
        .getByRole('textbox', { name: /^Identifier offset Y/ })
        .fill(Number(overlapOffset[1]) / 1000 + ' mm');
      await apply();
      await until(
        async () =>
          JSON.stringify(
            (await snapshot(p)).symbol_editor.pins.find((pin) => pin.id === first.id).label_offset,
          ) === JSON.stringify(overlapOffset),
      );
      assert.deepEqual(
        (await snapshot(p)).symbol_editor.pins.find((pin) => pin.id === first.id).position,
        first.position,
      );
      const label = svg.locator(`[data-pin-label="${first.id}"]`);
      let delayed = false;
      await p.route('**/bridge', async (route) => {
        const r = route.request().postDataJSON();
        if (r?.type === 'symbol_preview' && r.edit.kind === 'pin_label_position' && !delayed) {
          delayed = true;
          await new Promise((r) => setTimeout(r, 180));
        }
        await route.continue();
      });
      const box = await label.boundingBox();
      const anchor = await world(
          Number(second.position[0]) / 1000,
          Number(second.position[1]) / 1000 + 0.7,
        ),
        target = await world(2.2, 4.2);
      const hit = await label.evaluate((node) => {
        const b = node.getBoundingClientRect();
        return document
          .elementsFromPoint(b.x + b.width / 2, b.y + b.height / 2)
          .map((e) => e.closest('[data-pin-label],[data-pin]')?.dataset);
      });
      assert.equal(hit[0]?.pinLabel, first.id);
      assert.ok(hit.some((item) => item?.pin === second.id));
      await p.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await p.mouse.down();
      await p.mouse.move(
        box.x + box.width / 2 + target.x - anchor.x,
        box.y + box.height / 2 + target.y - anchor.y,
        { steps: 5 },
      );
      await p.mouse.up();
      await until(
        async () =>
          JSON.stringify(
            (await snapshot(p)).symbol_editor.pins.find((pin) => pin.id === first.id).label_offset,
          ) === '["7000","-1000"]',
      );
      await p.unroute('**/bridge');
      assert.equal(delayed, true);
      assert.deepEqual(
        (await snapshot(p)).symbol_editor.pins.find((pin) => pin.id === first.id).position,
        first.position,
      );
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(
        async () =>
          JSON.stringify(
            (await snapshot(p)).symbol_editor.pins.find((pin) => pin.id === first.id).label_offset,
          ) === JSON.stringify(overlapOffset),
      );
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(
        async () =>
          JSON.stringify(
            (await snapshot(p)).symbol_editor.pins.find((pin) => pin.id === first.id).label_offset,
          ) === '["7000","-1000"]',
      );
      await ready();
      await p.getByRole('button', { name: 'Pin 2', exact: true }).click();
      await p
        .getByRole('combobox', { name: 'Connector style', exact: true })
        .selectOption('square');
      await apply();
      await until(
        async () =>
          (await snapshot(p)).symbol_editor.pins.find((pin) => pin.id === second.id).marker ===
          'square',
      );
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      assert.deepEqual((await snapshot(p)).scene, before.scene);
      await p.screenshot({ path: resolve(root, 'target/ui/symbol-connectors.png') });
      await p
        .getByRole('button', { name: 'Save symbol revision to project', exact: true })
        .last()
        .click();
      await until(async () => !(await snapshot(p)).symbol_editor.dirty);
      const published = (await snapshot(p)).symbol_editor.published;
      await p.getByRole('button', { name: 'Close symbol editor', exact: true }).click();
      await until(async () => !(await snapshot(p)).symbol_editor);
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
      await choosePlacementSymbol(p, published);
      const d = p.getByRole('dialog', { name: 'Place symbol', exact: true });
      assert.equal(await d.locator('[data-pin-marker="triangle"]').count(), 1);
      await d.getByRole('textbox', { name: 'Designation', exact: true }).fill('-STYLED');
      await d.getByRole('textbox', { name: 'Origin X', exact: true }).fill('40 mm');
      await d.getByRole('textbox', { name: 'Origin Y', exact: true }).fill('40 mm');
      await d.getByRole('button', { name: 'Place device', exact: true }).click();
      await until(async () =>
        (await snapshot(p)).scene.some((r) => r.shape === 'symbol' && r.label === '-STYLED'),
      );
      const after = await snapshot(p);
      const connector = after.scene.find(
        (r) => r.shape === 'anchor' && r.symbol_pin?.id === first.id,
      );
      assert.deepEqual(connector.points, [[35, 45]]);
      assert.equal(connector.symbol_pin.marker, 'triangle');
      const rendered = p.locator(`.canvas [data-object="anchor:${connector.target.id}"]`);
      assert.equal(await rendered.locator('polygon[data-pin-marker="triangle"]').count(), 1);
      assert.equal(Number(await rendered.locator('.anchor-caption').getAttribute('x')), 42);
      assert.equal(Number(await rendered.locator('.anchor-caption').getAttribute('y')), 44);
      await pressAction(p, 'Save project');
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(saved.schema_version, 19);
      assert.equal(saved.symbols.schema_version, 3);
      await p.close();
      p = null;
      await replaceProject(saved);
      p = await page({ electrical: false });
      assert.deepEqual((await snapshot(p)).scene, after.scene);
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p.getByRole('button', { name: 'Symbol library', exact: true }).click();
      const library = p.getByRole('dialog', { name: 'Symbol library', exact: true });
      await library.locator(`[data-result-key="project:${published.split(':')[0]}"]`).click();
      assert.equal(
        await library.locator('.symbol-body-preview [data-pin-marker="triangle"]').count(),
        1,
      );
      await library
        .getByRole('button', { name: 'Add project revision to library', exact: true })
        .click();
      await until(async () => JSON.parse(await readFile(libraryFile, 'utf8')).schema_version === 3);
      assert.deepEqual(p.errors, []);
    } finally {
      if (p) await p.close();
      if (oldLibrary) await writeFile(libraryFile, oldLibrary);
      else await rm(libraryFile, { force: true });
      await replaceProject(original);
    }
  });
}
