import { openSymbolEditor } from './symbol-fixture.mjs';
/** Regression: existing symbol geometry needs real canvas selection and direct manipulation. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerSymbolGeometry({ page, until, project, replaceProject, baseline }) {
  test('existing symbol paths and pins select independently, drag, reshape and retain exact history', async () => {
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
    const world = (x, y) =>
      p.locator('#symbol-editor-panel svg.symbol-preview').evaluate(
        (svg, [x, y]) => {
          const point = new DOMPoint(x, y).matrixTransform(svg.getScreenCTM());
          return { x: point.x, y: point.y };
        },
        [x, y],
      );
    const click = async (x, y) => {
      const pt = await world(x, y);
      await p.mouse.click(pt.x, pt.y);
    };
    const drag = async (from, to) => {
      const a = await world(...from),
        b = await world(...to);
      await p.mouse.move(a.x, a.y);
      await p.mouse.down();
      await p.mouse.move(b.x, b.y, { steps: 4 });
      await p.mouse.up();
    };
    const undo = () => p.locator('.quick-access [data-action="document.undo"]').click();
    const redo = () => p.locator('.quick-access [data-action="document.redo"]').click();
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await openSymbolEditor(p);
    await p.getByRole('tabpanel', { name: 'Symbol definition', exact: true }).waitFor();
    const before = await snapshot();
    // Interior and surrounding space must not hit a large transparent body rectangle.
    await click(10, 5);
    assert.equal(
      await p.getByRole('spinbutton', { name: 'Rectangle width (µm)', exact: true }).count(),
      0,
    );
    let delayed = false;
    let delayedProtection = false;
    const trace = [];
    p.on('request', (request) => {
      if (request.url().endsWith('/bridge') && request.postDataJSON()?.type !== 'snapshot')
        trace.push(request.postDataJSON());
    });
    await p.route('**/bridge', async (route) => {
      const request = route.request().postDataJSON();
      if (request?.type === 'symbol_pending' && request.gesture && !delayedProtection) {
        delayedProtection = true;
        await new Promise((r) => setTimeout(r, 300));
      }
      if (route.request().postDataJSON()?.type === 'symbol_preview' && !delayed) {
        delayed = true;
        await new Promise((r) => setTimeout(r, 250));
      }
      await route.continue();
    });
    // Hit a few screen pixels away from a thin stroke, then immediately drag it.
    // A delayed tool-protection request must not keep selection's pointer capture alive.
    const near = await world(10, 0);
    await p.mouse.click(near.x, near.y - 3);
    await p.getByRole('spinbutton', { name: 'Rectangle width (µm)', exact: true }).waitFor();
    assert.equal(await p.locator('[data-rectangle-grip]').count(), 8);
    await drag([6, 0], [9, 2]);
    const moved = before.symbol_editor.strokes[0].map(([x, y]) => [
      String(BigInt(x) + 3000n),
      String(BigInt(y) + 2000n),
    ]);
    await until(
      async () =>
        JSON.stringify((await snapshot()).symbol_editor.strokes[0]) === JSON.stringify(moved),
    ).catch(async (error) => {
      throw new Error(
        `${error.message}: ${JSON.stringify({ trace, delayed, current: (await snapshot()).symbol_editor, status: await p.locator('.status-message').innerText(), errors: p.errors })}`,
      );
    });
    assert.equal(delayed, true);
    assert.equal(delayedProtection, true);
    await p.unroute('**/bridge');
    assert.deepEqual((await snapshot()).symbol_editor.pins, before.symbol_editor.pins);
    await undo();
    await until(
      async () =>
        JSON.stringify((await snapshot()).symbol_editor.strokes) ===
        JSON.stringify(before.symbol_editor.strokes),
    );
    await redo();
    await until(
      async () =>
        JSON.stringify((await snapshot()).symbol_editor.strokes[0]) === JSON.stringify(moved),
    );
    const setback = p.getByRole('spinbutton', { name: /^Rectangle chamfer setback/ });
    await setback.fill('1 mm');
    await setback.press('Enter');
    await until(async () => (await snapshot()).symbol_editor.strokes[0].length === 9);
    const chamfered = (await snapshot()).symbol_editor;
    assert.deepEqual(chamfered.strokes[0][0], chamfered.strokes[0].at(-1));
    assert.deepEqual(chamfered.pins, before.symbol_editor.pins);
    await undo();
    await until(
      async () =>
        JSON.stringify((await snapshot()).symbol_editor.strokes[0]) === JSON.stringify(moved),
    );
    // Closed outlines retain their shared first/last vertex while reshaping a corner.
    await drag([3, 2], [1, 1]);
    const reshaped = structuredClone(moved);
    reshaped[0] = reshaped[reshaped.length - 1] = ['1000', '1000'];
    for (let i = 1; i < 4; i++) {
      if (moved[i][0] === moved[0][0]) reshaped[i][0] = '1000';
      if (moved[i][1] === moved[0][1]) reshaped[i][1] = '1000';
    }
    await until(
      async () =>
        JSON.stringify((await snapshot()).symbol_editor.strokes[0]) === JSON.stringify(reshaped),
    );
    await p.getByRole('button', { name: 'Edit individual vertices' }).click();
    const vertex = p.getByRole('spinbutton', { name: /^Vertex 2 X/ });
    await vertex.focus();
    const canvas = p.locator('#symbol-editor-panel svg.symbol-preview');
    assert.equal(await canvas.locator('.inspected-vertex').getAttribute('data-vertex-source'), '1');
    await canvas.locator('[data-vertex-source="0"]').click();
    await until(
      async () => (await p.locator('.symbol-inspector .active-vertex th').innerText()) === '1',
    );
    await vertex.fill('24 mm');
    await vertex.press('Enter');
    await until(async () => (await snapshot()).symbol_editor.strokes[0][1][0] === '24000');
    await undo();
    await until(
      async () =>
        JSON.stringify((await snapshot()).symbol_editor.strokes[0]) === JSON.stringify(reshaped),
    );
    const oldBox = await p
      .locator('#symbol-editor-panel svg.symbol-preview')
      .getAttribute('viewBox');
    const fit = p.getByRole('button', { name: 'Fit symbol definition', exact: true });
    await fit.click();
    await until(
      async () =>
        (await p.locator('#symbol-editor-panel svg.symbol-preview').getAttribute('viewBox')) !==
          oldBox && (await fit.isEnabled()),
    );
    const radius = await p
      .locator('[data-rectangle-grip]')
      .first()
      .evaluate((handle) => Number(handle.getAttribute('width')) * handle.getScreenCTM().a);
    assert.ok(Math.abs(radius - 8) < 0.01, `vertex hit radius after Fit: ${radius}`);
    // Pins are independent, retain identity and update their contextual exact controls.
    await drag([-5, 5], [-8, 9]);
    await until(async () =>
      (await snapshot()).symbol_editor.pins.some(
        (pin) => pin.label === '1' && pin.position[0] === '-8000' && pin.position[1] === '9000',
      ),
    ).catch(async (error) => {
      throw new Error(
        `${error.message}: ${JSON.stringify({ trace, current: (await snapshot()).symbol_editor, status: await p.locator('.status-message').innerText(), errors: p.errors })}`,
      );
    });
    assert.equal(
      await p.getByRole('textbox', { name: 'Pin X (µm)', exact: true }).inputValue(),
      '-8000',
    );
    await undo();
    await until(
      async () =>
        JSON.stringify((await snapshot()).symbol_editor.pins) ===
        JSON.stringify(before.symbol_editor.pins),
    );
    await redo();
    await until(async () =>
      (await snapshot()).symbol_editor.pins.some(
        (pin) => pin.label === '1' && pin.position[0] === '-8000',
      ),
    );
    const current = await snapshot();
    // Escape drops the preview, including after pointer capture has started.
    const a = await world(-8, 9),
      b = await world(-10, 12);
    await p.mouse.move(a.x, a.y);
    await p.mouse.down();
    await p.mouse.move(b.x, b.y);
    await p.keyboard.press('Escape');
    await p.mouse.up();
    await until(
      async () =>
        await p
          .getByRole('button', { name: 'Save symbol revision to project', exact: true })
          .last()
          .isEnabled(),
    );
    assert.deepEqual((await snapshot()).symbol_editor, current.symbol_editor);
    assert.deepEqual((await snapshot()).revision, before.revision);
    await click(10, 7);
    await until(
      async () =>
        (await p.locator('[data-rectangle-grip]').count()) === 0 &&
        (await p.getByRole('textbox', { name: 'Pin X (µm)', exact: true }).count()) === 0,
    );
    await p
      .getByRole('button', { name: 'Save symbol revision to project', exact: true })
      .last()
      .click();
    await until(async () => (await snapshot()).symbol_editor.dirty === false);
    await p.getByRole('button', { name: 'Close symbol editor', exact: true }).click();
    await until(async () => !(await snapshot()).symbol_editor);
    await p.locator('.quick-access [data-action="document.save"]').click();
    await until(async () => !(await snapshot()).dirty);
    const saved = JSON.parse(await readFile(project(), 'utf8'));
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(saved);
    const reopened = await page({ electrical: false });
    await reopened.getByRole('tab', { name: 'Library', exact: true }).click();
    await openSymbolEditor(reopened);
    await reopened.getByRole('tabpanel', { name: 'Symbol definition', exact: true }).waitFor();
    const body = await reopened.evaluate(
      async () =>
        (
          await (
            await fetch('/bridge', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: '{"type":"snapshot"}',
            })
          ).json()
        ).ok.snapshot.symbol_editor,
    );
    assert.deepEqual(body.strokes, current.symbol_editor.strokes);
    assert.deepEqual(body.pins, current.symbol_editor.pins);
    assert.deepEqual(reopened.errors, []);
    await reopened.close();
    await replaceProject(original);
  });
}
